//! Authentication forms and exact reference presentation. Session mutations are
//! supplied as typed actions so routing/cache ownership stays in the app layer.

use guru_api_client::{
    ApiError,
    contracts::{LoginRequest, Me, RegisterRequest},
};
use guru_ui::{Alert, Button, Card, TextField};
use leptos::prelude::*;
use leptos_router::{
    NavigateOptions,
    components::A,
    hooks::{use_location, use_navigate, use_query_map},
};

use crate::{AppConfig, BUILD_ID, i18n::t, queries::use_api_queries};

pub type AuthAction<Request> = Action<Request, Result<Me, ApiError>>;

#[component]
fn AuthShell(
    route: &'static str,
    title: String,
    footer: AnyView,
    children: Children,
) -> impl IntoView {
    let config = expect_context::<AppConfig>();
    view! {
        <main class="flex min-h-screen items-center justify-center px-4 py-12"
            data-route=route data-build-id=BUILD_ID data-api-origin=config.api_origin>
            <div class="w-full max-w-sm">
                <div class="mb-8 text-center">
                    <div class="mx-auto mb-3 flex h-11 w-11 items-center justify-center rounded-xl bg-brand text-lg font-bold text-on-brand">"Г"</div>
                    <p class="text-sm text-ink-muted">{t("app.tagline")}</p>
                </div>
                <Card class_name="p-6">
                    <h1 class="mb-5 text-xl font-semibold">{title}</h1>
                    {children()}
                </Card>
                <p class="mt-5 text-center text-sm text-ink-muted">{footer}</p>
            </div>
        </main>
    }
}

pub(super) fn error_message(error: &ApiError) -> String {
    error
        .server_message()
        .map(str::to_owned)
        .unwrap_or_else(|| t("errors.generic"))
}

fn field_error(error: &ApiError, field: &str) -> Option<String> {
    if error.code() == Some("validation_failed")
        && error
            .details()
            .and_then(|details| details.get("field"))
            .and_then(serde_json::Value::as_str)
            == Some(field)
    {
        error.server_message().map(str::to_owned)
    } else {
        None
    }
}

fn registration_message(error: &ApiError) -> Option<String> {
    (!["email", "name", "password"]
        .iter()
        .any(|field| field_error(error, field).is_some()))
    .then(|| error_message(error))
}

fn current_error<Request: 'static>(action: AuthAction<Request>) -> Option<ApiError> {
    if action.pending().get() {
        None
    } else {
        action.value().get().and_then(Result::err)
    }
}

/// The login form accepts the app's typed action. Only a pending request
/// disables submission, and the API's error text is shown verbatim.
#[component]
pub fn LoginPage(action: AuthAction<LoginRequest>) -> impl IntoView {
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let pending = action.pending();
    let footer = view! {
        {t("auth.noAccount")} " "
        <A href="/register" attr:class="font-medium text-brand hover:underline">{t("auth.toRegister")}</A>
    }.into_any();
    view! {
        <AuthShell route="login" title=t("auth.loginTitle") footer=footer>
            <form class="flex flex-col gap-4" novalidate=true on:submit=move |event| {
                event.prevent_default();
                if !pending.get_untracked() {
                    action.dispatch_local(LoginRequest {
                        email: email.get_untracked(),
                        password: password.get_untracked(),
                    });
                }
            }>
                {move || current_error(action).map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                <TextField label=t("auth.email") input_type="email" attr:autocomplete="email" attr:required=true
                    value=email on_change=Callback::new(move |value| email.set(value)) />
                <TextField label=t("auth.password") input_type="password" attr:autocomplete="current-password" attr:required=true
                    value=password on_change=Callback::new(move |value| password.set(value)) />
                <Button button_type="submit" attr:disabled=move || pending.get() class_name="mt-1 w-full">{t("auth.login")}</Button>
            </form>
        </AuthShell>
    }
}

/// Registration preserves API validation ordering, field association and
/// general-error fallback. Editing a field does not clear a server error until
/// the next submission, matching the existing mutation behavior.
#[component]
pub fn RegisterPage(action: AuthAction<RegisterRequest>) -> impl IntoView {
    let email = RwSignal::new(String::new());
    let name = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let pending = action.pending();
    let footer = view! {
        {t("auth.haveAccount")} " "
        <A href="/login" attr:class="font-medium text-brand hover:underline">{t("auth.toLogin")}</A>
    }
    .into_any();
    let field_message = move |field| {
        current_error(action)
            .and_then(|error| field_error(&error, field))
            .unwrap_or_default()
    };
    view! {
        <AuthShell route="register" title=t("auth.registerTitle") footer=footer>
            <form class="flex flex-col gap-4" novalidate=true on:submit=move |event| {
                event.prevent_default();
                if !pending.get_untracked() {
                    action.dispatch_local(RegisterRequest {
                        name: name.get_untracked(),
                        email: email.get_untracked(),
                        password: password.get_untracked(),
                    });
                }
            }>
                {move || current_error(action).and_then(|error| registration_message(&error)).map(|message| view! { <Alert>{message}</Alert> })}
                <TextField label=t("auth.name") attr:autocomplete="name" attr:required=true value=name
                    error=move || field_message("name") on_change=Callback::new(move |value| name.set(value)) />
                <TextField label=t("auth.email") input_type="email" attr:autocomplete="email" attr:required=true value=email
                    error=move || field_message("email") on_change=Callback::new(move |value| email.set(value)) />
                <TextField label=t("auth.password") input_type="password" attr:autocomplete="new-password" attr:required=true
                    value=password hint=t("auth.passwordHint") error=move || field_message("password")
                    on_change=Callback::new(move |value| password.set(value)) />
                <Button button_type="submit" attr:disabled=move || pending.get() class_name="mt-1 w-full">{t("auth.register")}</Button>
            </form>
        </AuthShell>
    }
}

/// The route guard supplies a relative URL. Reject network-path references and
/// backslash-prefixed forms so a query string never becomes a navigation to
/// another origin.
fn login_destination(redirect: Option<&str>) -> String {
    redirect
        .filter(|path| path.starts_with('/') && !path.starts_with("//") && !path.starts_with("/\\"))
        .unwrap_or("/")
        .to_owned()
}

#[component]
pub fn LoginRoute() -> impl IntoView {
    let queries = use_api_queries();
    let query = use_query_map();
    let navigate = use_navigate();
    let action = Action::new_local(move |body: &LoginRequest| {
        let queries = queries.clone();
        let body = body.clone();
        let destination = login_destination(query.get_untracked().get("redirect").as_deref());
        let navigate = navigate.clone();
        async move {
            let queries = queries?;
            let epoch = queries.cache.auth_epoch();
            let me = queries.api().login(&body).await?;
            if queries.accept_me(epoch, me.clone()) {
                navigate(&destination, NavigateOptions::default());
            }
            Ok(me)
        }
    });
    view! { <LoginPage action=action /> }
}

#[component]
pub fn RegisterRoute() -> impl IntoView {
    let queries = use_api_queries();
    let navigate = use_navigate();
    let action = Action::new_local(move |body: &RegisterRequest| {
        let queries = queries.clone();
        let body = body.clone();
        let navigate = navigate.clone();
        async move {
            let queries = queries?;
            let epoch = queries.cache.auth_epoch();
            let me = queries.api().register(&body).await?;
            if queries.accept_me(epoch, me.clone()) {
                navigate("/", NavigateOptions::default());
            }
            Ok(me)
        }
    });
    view! { <RegisterPage action=action /> }
}

// Preserve the default React router error boundary used by a failed session
// load. The framework's disclosure is English in the existing application.
#[component]
fn SessionRouteError(error: ApiError) -> impl IntoView {
    let expanded = RwSignal::new(false);
    let message = error
        .server_message()
        .map(str::to_owned)
        .unwrap_or_else(|| match error {
            ApiError::Transport { .. } => "Failed to fetch".to_owned(),
            error => error.to_string(),
        });
    view! {
        <div style="padding: 0.5rem; max-width: 100%;">
            <div style="display: flex; align-items: center; gap: 0.5rem;">
                <strong style="font-size: 1rem;">"Something went wrong!"</strong>
                <button style="appearance: none; font-size: 0.6em; border: 1px solid; padding: 0.1rem 0.2rem; font-weight: bold; border-radius: 0.25rem;"
                    on:click=move |_| expanded.update(|value| *value = !*value)>
                    {move || if expanded.get() { "Hide Error" } else { "Show Error" }}
                </button>
            </div>
            <div style="height: 0.25rem;"></div>
            <Show when=move || expanded.get()>
                <div><pre style="font-size: 0.7em; border: 1px solid red; border-radius: 0.25rem; padding: 0.3rem; color: red; overflow: auto;"><code>{message.clone()}</code></pre></div>
            </Show>
        </div>
    }
}

/// Every protected route resolves the same session cache before mounting private
/// content. A confirmed 401 sends the browser back to the requested internal URL.
#[component]
pub fn AuthGuard(children: ChildrenFn) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => {
            return view! { <SessionRouteError error=error /> }.into_any();
        }
    };
    let location = use_location();
    let navigate = use_navigate();
    let cache = queries.cache;
    let me = queries.me.observe(move || Some(cache.auth_epoch()));
    let queries = StoredValue::new_local(queries);
    Effect::new(move |_| {
        let epoch = cache.auth_epoch();
        if me.error().is_some_and(|error| error.is_unauthenticated()) {
            if queries.with_value(|queries| queries.reject_me(epoch)) {
                let mut target = location.pathname.get_untracked();
                let search = location.search.get_untracked();
                if !search.is_empty() {
                    target.push('?');
                    target.push_str(&search);
                }
                target.push_str(&location.hash.get_untracked());
                let redirect = percent_encoding::utf8_percent_encode(
                    &target,
                    percent_encoding::NON_ALPHANUMERIC,
                );
                navigate(
                    &format!("/login?redirect={redirect}"),
                    NavigateOptions {
                        replace: true,
                        ..Default::default()
                    },
                );
            }
        } else if let Some(user) = me.data()
            && cache.session_user_untracked() != Some(user.id)
        {
            queries.with_value(|queries| queries.accept_me(epoch, user));
        }
    });
    let ready = Memo::new(move |_| {
        !me.error().is_some_and(|error| error.is_unauthenticated())
            && cache
                .session_key()
                .zip(me.data())
                .is_some_and(|(session, user)| session.user_id == user.id)
    });
    view! {
        <Show when=move || ready.get() fallback=move || {
            me.error().filter(|error| !error.is_unauthenticated()).map(|error| view! {
                <SessionRouteError error=error />
            })
        }>
            {children()}
        </Show>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;
    use guru_api_client::contracts::{ErrorBody, ErrorDetail};
    use serde_json::json;

    fn http_error(
        status: u16,
        code: &str,
        message: &str,
        details: Option<serde_json::Value>,
    ) -> ApiError {
        ApiError::Http {
            status,
            body: Some(Box::new(ErrorBody {
                error: ErrorDetail {
                    code: code.into(),
                    message: message.into(),
                    details,
                },
            })),
            retry_after: None,
        }
    }

    #[test]
    fn known_registration_validation_is_inline_and_unknown_errors_are_general() {
        let password = http_error(
            422,
            "validation_failed",
            "Пароль слишком длинный.",
            Some(json!({"field":"password"})),
        );
        assert_eq!(
            field_error(&password, "password").as_deref(),
            Some("Пароль слишком длинный.")
        );
        assert_eq!(field_error(&password, "email"), None);
        assert_eq!(registration_message(&password), None);
        let unknown = http_error(
            422,
            "validation_failed",
            "Другая ошибка.",
            Some(json!({"field":"unknown"})),
        );
        assert_eq!(
            registration_message(&unknown).as_deref(),
            Some("Другая ошибка.")
        );
        let duplicate = http_error(
            409,
            "email_taken",
            "Пользователь с таким email уже существует.",
            None,
        );
        assert_eq!(
            registration_message(&duplicate),
            duplicate.server_message().map(str::to_owned)
        );
        let transport = ApiError::Transport {
            message: "connection failed".into(),
        };
        assert_eq!(error_message(&transport), t("errors.generic"));
    }

    #[test]
    fn login_destination_preserves_internal_query_and_hash() {
        assert_eq!(
            login_destination(Some(
                "/projects/id/passport?source=direct#passport-source-direct"
            )),
            "/projects/id/passport?source=direct#passport-source-direct"
        );
        for invalid in [
            None,
            Some(""),
            Some("https://example.test/"),
            Some("//example.test/"),
            Some("/\\example.test/"),
        ] {
            assert_eq!(login_destination(invalid), "/");
        }
    }
}
