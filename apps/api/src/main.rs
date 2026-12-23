//! GURU API binary: `serve`, `migrate`, `openapi`, `create-user`.

use std::net::SocketAddr;

use anyhow::Context;
use clap::{Parser, Subcommand};
use tracing_subscriber::EnvFilter;

/// glibc keeps the peak of large project reads (evaluation reports) in its per-thread arenas for the process lifetime.
/// jemalloc returns unused pages to the system from a background thread.
#[global_allocator]
static ALLOCATOR: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

#[derive(Parser)]
#[command(name = "guru-api", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run migrations, then serve HTTP.
    Serve(Box<ServeArgs>),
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
    /// Set an account role: `admin` sees every project, `user` only its own.
    SetRole {
        #[command(flatten)]
        db: DbArgs,
        #[arg(long)]
        email: String,
        #[arg(long, value_parser = ["admin", "user"])]
        role: String,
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
    #[command(flatten)]
    yandex: YandexArgs,
}

/// Yandex data sources (docs/integrations/yandex.md). All optional: without them the passport sources report
/// «не настроено». Secret values are never printed (`hide_env_values`).
#[derive(clap::Args, Clone)]
struct YandexArgs {
    #[arg(long, env = "YANDEX_CLIENT_ID", hide_env_values = true)]
    yandex_client_id: Option<String>,
    #[arg(long, env = "YANDEX_CLIENT_SECRET", hide_env_values = true)]
    yandex_client_secret: Option<String>,
    /// A separate OAuth application approved for the Direct API (falls back to `YANDEX_CLIENT_ID`).
    #[arg(long, env = "YANDEX_DIRECT_CLIENT_ID", hide_env_values = true)]
    yandex_direct_client_id: Option<String>,
    #[arg(long, env = "YANDEX_DIRECT_CLIENT_SECRET", hide_env_values = true)]
    yandex_direct_client_secret: Option<String>,
    /// The redirect URI registered at Yandex; must end with `/api/integrations/yandex/callback`.
    #[arg(
        long,
        env = "YANDEX_REDIRECT_URI",
        default_value = "https://guru-api.shamiladze.com/api/integrations/yandex/callback"
    )]
    yandex_redirect_uri: String,
    #[arg(long, env = "YANDEX_CLOUD_API_KEY", hide_env_values = true)]
    yandex_cloud_api_key: Option<String>,
    #[arg(long, env = "YANDEX_CLOUD_FOLDER_ID", hide_env_values = true)]
    yandex_cloud_folder_id: Option<String>,
    /// Testing only: every Yandex provider at this base URL (a local stub).
    #[arg(long, env = "YANDEX_API_BASE", hide = true)]
    yandex_api_base: Option<String>,
    /// 32 random bytes, base64: the master key that seals OAuth tokens. Without it no grant is stored.
    #[arg(long, env = "GURU_TOKEN_KEY", hide_env_values = true)]
    token_key: Option<String>,
    /// The web app origin the OAuth callback returns to; defaults to the first of `GURU_CORS_ORIGINS`.
    #[arg(long, env = "GURU_WEB_ORIGIN")]
    web_origin: Option<String>,
}

fn present(v: &Option<String>) -> Option<String> {
    v.as_ref()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}

fn integrations(
    y: &YandexArgs,
    cors_origins: &[String],
) -> anyhow::Result<guru_http::Integrations> {
    use guru_integrations::yandex::{CloudSearch, Endpoints, OAuthApp, Yandex, YandexConfig};
    let app = |id: &Option<String>, secret: &Option<String>| {
        Some(OAuthApp {
            client_id: present(id)?,
            client_secret: present(secret)?,
        })
    };
    let token_cipher = match present(&y.token_key) {
        Some(k) => Some(
            guru_integrations::secrets::TokenCipher::from_base64(&k)
                .map_err(|_| anyhow::anyhow!("GURU_TOKEN_KEY must be 32 random bytes in base64"))?,
        ),
        None => None,
    };
    let config = YandexConfig {
        app: app(&y.yandex_client_id, &y.yandex_client_secret),
        direct_app: app(&y.yandex_direct_client_id, &y.yandex_direct_client_secret),
        redirect_uri: y.yandex_redirect_uri.trim().to_owned(),
        cloud: present(&y.yandex_cloud_api_key)
            .zip(present(&y.yandex_cloud_folder_id))
            .map(|(api_key, folder_id)| CloudSearch { api_key, folder_id }),
        endpoints: present(&y.yandex_api_base)
            .map(|b| Endpoints::all_at(&b))
            .unwrap_or_default(),
    };
    tracing::info!(
        oauth = config.app.is_some(),
        direct_app = config.direct_app.is_some(),
        wordstat = config.cloud.is_some(),
        token_key = token_cipher.is_some(),
        stub = config.endpoints.oauth != Endpoints::default().oauth,
        "yandex sources configured"
    );
    Ok(guru_http::Integrations {
        yandex: Yandex::new(config),
        token_cipher,
        web_origin: present(&y.web_origin)
            .or_else(|| cors_origins.first().cloned())
            .unwrap_or_default(),
    })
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
        Command::SetRole { db, email, role } => {
            let pool = guru_db::connect(&db.database_url)
                .await
                .context("connect to database")?;
            guru_db::migrate(&pool).await.context("run migrations")?;
            if !guru_db::users::set_role(&pool, &email, &role).await? {
                anyhow::bail!("no user with this email");
            }
            println!("role set to {role}");
        }
        Command::Serve(args) => serve(*args).await?,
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

    let cors_origins: Vec<String> = args
        .cors_origins
        .into_iter()
        .filter(|o| !o.trim().is_empty())
        .collect();
    let state = guru_http::AppState {
        pool,
        integrations: integrations(&args.yandex, &cors_origins)?,
        config: guru_http::HttpConfig {
            allow_signup: args.allow_signup,
            cookie_secure: args.cookie_secure,
            cors_origins,
        },
    };
    let listener = tokio::net::TcpListener::bind(args.bind)
        .await
        .with_context(|| format!("bind {}", args.bind))?;
    // Background jobs (TECH.md): the hourly cleanup and the Direct report imports run next to the server.
    guru_http::jobs::schedule_maintenance(&state.pool)
        .await
        .context("schedule maintenance jobs")?;
    let worker = guru_jobs::Worker::new(
        state.pool.clone(),
        guru_jobs::WorkerConfig::default(),
        guru_http::jobs::handlers(state.clone()),
    );
    let (stop, stopped) = tokio::sync::watch::channel(false);
    let worker = tokio::spawn(worker.run(stopped));

    tracing::info!(addr = %args.bind, allow_signup = args.allow_signup, "GURU API listening");
    let served = guru_http::serve_until(
        listener,
        guru_http::router(state),
        guru_http::shutdown_signal(),
    )
    .await;
    // The worker finishes the job in hand; a job cut off here is claimed again when its lease passes.
    let _ = stop.send(true);
    if tokio::time::timeout(std::time::Duration::from_secs(30), worker)
        .await
        .is_err()
    {
        tracing::warn!("job worker did not stop in 30 s");
    }
    served.context("server error")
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
