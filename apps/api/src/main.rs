//! GURU API binary: `serve`, `migrate`, `openapi`, `create-user`.

use std::net::SocketAddr;

use anyhow::Context;
use clap::{Parser, Subcommand};
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(name = "guru-api", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run migrations, then serve HTTP.
    Serve(ServeArgs),
    /// Apply pending database migrations and exit.
    Migrate(DbArgs),
    /// Print the OpenAPI document as JSON to stdout.
    Openapi,
    /// Create a user with a personal organization. Prompts for the password.
    CreateUser {
        #[command(flatten)]
        db: DbArgs,
        #[arg(long)]
        email: String,
        #[arg(long)]
        name: String,
    },
}

#[derive(clap::Args, Clone)]
struct DbArgs {
    #[arg(long, env = "DATABASE_URL")]
    database_url: String,
}

#[derive(clap::Args, Clone)]
struct ServeArgs {
    #[command(flatten)]
    db: DbArgs,
    #[arg(long, env = "GURU_BIND", default_value = "127.0.0.1:8080")]
    bind: SocketAddr,
    /// Serve Swagger UI at `/docs` (OpenAPI document at `/openapi.json`).
    #[arg(long, env = "GURU_SWAGGER", default_value_t = false)]
    swagger: bool,
    #[arg(long, env = "GURU_ALLOW_SIGNUP", default_value_t = false)]
    allow_signup: bool,
    #[arg(long, env = "GURU_COOKIE_SECURE", default_value_t = true)]
    cookie_secure: bool,
    /// Comma-separated browser origins allowed to call the API with cookies.
    #[arg(
        long,
        env = "GURU_CORS_ORIGINS",
        value_delimiter = ',',
        default_value = ""
    )]
    cors_origins: Vec<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    let command = Cli::parse().command;

    if !matches!(command, Command::Openapi) {
        init_tracing();
    }

    match command {
        Command::Openapi => {
            println!("{}", guru_http::openapi_json());
        }
        Command::Migrate(db) => {
            let pool = guru_db::connect(&db.database_url)
                .await
                .context("connect to database")?;
            guru_db::migrate(&pool).await.context("run migrations")?;
            tracing::info!("migrations applied");
        }
        Command::CreateUser { db, email, name } => create_user(db, &email, &name).await?,
        Command::Serve(args) => serve(args).await?,
    }
    Ok(())
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,tower_http=info"));
    let json = std::env::var("GURU_LOG_JSON").is_ok_and(|v| v == "1" || v == "true");
    let builder = tracing_subscriber::fmt().with_env_filter(filter);
    if json {
        builder.json().init()
    } else {
        builder.init()
    }
}

async fn serve(args: ServeArgs) -> anyhow::Result<()> {
    let pool = guru_db::connect(&args.db.database_url)
        .await
        .context("connect to database")?;
    guru_db::migrate(&pool).await.context("run migrations")?;

    let cleanup_pool = pool.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(3600));
        loop {
            tick.tick().await;
            match guru_db::sessions::delete_expired(&cleanup_pool).await {
                Ok(n) if n > 0 => tracing::info!(deleted = n, "expired sessions removed"),
                Ok(_) => {}
                Err(e) => tracing::warn!(error = %e, "session cleanup failed"),
            }
        }
    });

    let state = guru_http::AppState {
        pool,
        config: guru_http::HttpConfig {
            allow_signup: args.allow_signup,
            swagger: args.swagger,
            cookie_secure: args.cookie_secure,
            cors_origins: args
                .cors_origins
                .into_iter()
                .filter(|o| !o.trim().is_empty())
                .collect(),
        },
    };
    let listener = tokio::net::TcpListener::bind(args.bind)
        .await
        .with_context(|| format!("bind {}", args.bind))?;
    tracing::info!(addr = %args.bind, allow_signup = args.allow_signup, "GURU API listening");
    guru_http::serve(listener, guru_http::router(state))
        .await
        .context("server error")
}

async fn create_user(db: DbArgs, email: &str, name: &str) -> anyhow::Result<()> {
    let email = guru_auth::normalize_email(email).context("email")?;
    let name = guru_auth::normalize_name(name).context("name")?;
    let password = rpassword::prompt_password("Password: ")?;
    guru_auth::validate_password(&password).context("password")?;
    if rpassword::prompt_password("Repeat password: ")? != password {
        anyhow::bail!("passwords do not match");
    }
    let hash = guru_auth::hash_password(&password);
    let pool = guru_db::connect(&db.database_url)
        .await
        .context("connect to database")?;
    guru_db::migrate(&pool).await.context("run migrations")?;
    let user = guru_db::users::create_with_personal_org(&pool, &email, &name, &hash)
        .await
        .context("create user")?;
    println!("created user {} <{}>", user.id, user.email);
    Ok(())
}
