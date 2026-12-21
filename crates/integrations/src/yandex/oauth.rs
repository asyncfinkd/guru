//! Yandex ID OAuth (legacy `yandex-webmaster.cjs` `begin` / `tokens` / `refresh`): the authorize URL with PKCE
//! (S256) and state, the code exchange, refresh, the scope check, revoke, and the account identity.

use base64::Engine;
use rand::RngCore;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::{Provider, Raw, Source, Yandex, YandexError, YandexResult};

/// `n` random bytes as base64url without padding.
pub fn random_token(n: usize) -> String {
    let mut bytes = vec![0u8; n];
    rand::thread_rng().fill_bytes(&mut bytes);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// SHA-256 of a value; states and cookie bindings are stored only as this digest.
pub fn digest(value: &str) -> Vec<u8> {
    Sha256::digest(value.as_bytes()).to_vec()
}

/// A PKCE pair: the verifier stays on the server, the challenge goes to Yandex.
#[derive(Clone)]
pub struct Pkce {
    pub verifier: String,
    pub challenge: String,
}

impl Pkce {
    pub fn new() -> Self {
        Self::from_verifier(random_token(48))
    }

    pub fn from_verifier(verifier: String) -> Self {
        let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(Sha256::digest(verifier.as_bytes()));
        Self {
            verifier,
            challenge,
        }
    }
}

impl Default for Pkce {
    fn default() -> Self {
        Self::new()
    }
}

/// An issued grant. `Debug` hides the token values.
#[derive(Clone, PartialEq, Eq)]
pub struct Tokens {
    pub access: String,
    pub refresh: String,
    pub expires_in: i64,
    /// The scopes Yandex reports; the requested one when the answer has none.
    pub scope: String,
}

impl std::fmt::Debug for Tokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tokens")
            .field("access", &"***")
            .field("refresh", &"***")
            .field("expires_in", &self.expires_in)
            .field("scope", &self.scope)
            .finish()
    }
}

/// The Yandex ID account of a grant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub id: String,
    pub login: String,
}

#[derive(Deserialize)]
struct TokenAnswer {
    access_token: Option<String>,
    refresh_token: Option<String>,
    expires_in: Option<i64>,
    token_type: Option<String>,
    scope: Option<String>,
    error: Option<String>,
}

/// The token endpoint answer → tokens, or the legacy code: `invalid_grant` means the grant is gone.
pub fn parse_tokens(raw: &Raw, required_scope: &str) -> YandexResult<Tokens> {
    parse_tokens_with_fallback(raw, required_scope, required_scope)
}

fn parse_tokens_with_fallback(
    raw: &Raw,
    required_scope: &str,
    fallback_scope: &str,
) -> YandexResult<Tokens> {
    let answer: Option<TokenAnswer> = serde_json::from_slice(&raw.body).ok();
    if raw.status != 200 || answer.as_ref().is_none_or(|a| a.error.is_some()) {
        return Err(match answer.as_ref().and_then(|a| a.error.as_deref()) {
            Some("invalid_grant") => YandexError::AuthorizationRevoked,
            Some("invalid_client") => YandexError::InvalidClient,
            Some("invalid_scope") => YandexError::InvalidScope,
            _ => YandexError::OAuthExchangeFailed,
        });
    }
    let a = answer.expect("checked");
    let (Some(access), Some(refresh), Some(expires_in)) =
        (a.access_token, a.refresh_token, a.expires_in)
    else {
        return Err(YandexError::OAuthInvalidTokens);
    };
    if access.is_empty()
        || refresh.is_empty()
        || access.len() > 4096
        || refresh.len() > 4096
        || expires_in <= 0
        || !a
            .token_type
            .is_some_and(|t| t.eq_ignore_ascii_case("bearer"))
    {
        return Err(YandexError::OAuthInvalidTokens);
    }
    let scope = match a.scope {
        Some(s) => {
            if !guru_domain::yandex::scope_covers(&s, required_scope) {
                return Err(YandexError::PermissionMissing);
            }
            s
        }
        None => fallback_scope.to_owned(),
    };
    Ok(Tokens {
        access,
        refresh,
        expires_in,
        scope,
    })
}

impl Yandex {
    /// `https://oauth.yandex.ru/authorize?response_type=code&client_id&redirect_uri&scope&state&code_challenge&
    /// code_challenge_method=S256`.
    pub fn authorize_url(&self, source: Source, state: &str, pkce: &Pkce) -> YandexResult<String> {
        let scope = source.oauth_scope().ok_or(YandexError::NotConfigured)?;
        self.authorize_url_with_scope(source, state, pkce, scope)
    }

    pub fn authorize_url_with_scope(
        &self,
        source: Source,
        state: &str,
        pkce: &Pkce,
        scope: &str,
    ) -> YandexResult<String> {
        let app = self
            .config
            .app_for(source)
            .ok_or(YandexError::NotConfigured)?;
        if self.config.redirect_uri.is_empty() {
            return Err(YandexError::NotConfigured);
        }
        let mut url = url::Url::parse(&self.url(Provider::OAuth, "/authorize"))
            .map_err(|_| YandexError::NotConfigured)?;
        url.query_pairs_mut()
            .append_pair("response_type", "code")
            .append_pair("client_id", &app.client_id)
            .append_pair("redirect_uri", &self.config.redirect_uri)
            .append_pair("scope", scope)
            .append_pair("state", state)
            .append_pair("code_challenge", &pkce.challenge)
            .append_pair("code_challenge_method", "S256");
        if source == Source::Metrika {
            // Let the user choose the Yandex account even when a session already exists.
            url.query_pairs_mut().append_pair("force_confirm", "yes");
        }
        Ok(url.into())
    }

    async fn token_request(&self, form: &[(&str, &str)]) -> YandexResult<Raw> {
        let req = self
            .http()
            .post(self.url(Provider::OAuth, "/token"))
            .header("Accept", "application/json")
            .form(form);
        self.send(Provider::OAuth, req).await
    }

    /// Exchanges the authorization code (with the PKCE verifier) and checks the granted scope.
    pub async fn exchange_code(
        &self,
        source: Source,
        code: &str,
        verifier: &str,
    ) -> YandexResult<(String, Tokens)> {
        let scope = source.oauth_scope().ok_or(YandexError::NotConfigured)?;
        self.exchange_code_with_scope(source, code, verifier, scope)
            .await
    }

    pub async fn exchange_code_with_scope(
        &self,
        source: Source,
        code: &str,
        verifier: &str,
        scope: &str,
    ) -> YandexResult<(String, Tokens)> {
        let app = self
            .config
            .app_for(source)
            .ok_or(YandexError::NotConfigured)?;
        let raw = self
            .token_request(&[
                ("grant_type", "authorization_code"),
                ("code", code),
                ("client_id", &app.client_id),
                ("client_secret", &app.client_secret),
                ("redirect_uri", &self.config.redirect_uri),
                ("code_verifier", verifier),
            ])
            .await?;
        Ok((app.client_id.clone(), parse_tokens(&raw, scope)?))
    }

    /// Refreshes a grant issued to `client_id`.
    pub async fn refresh(
        &self,
        source: Source,
        client_id: &str,
        refresh_token: &str,
    ) -> YandexResult<Tokens> {
        let scope = source.oauth_scope().ok_or(YandexError::NotConfigured)?;
        self.refresh_with_scope(source, client_id, refresh_token, scope)
            .await
    }

    pub async fn refresh_with_scope(
        &self,
        source: Source,
        client_id: &str,
        refresh_token: &str,
        previous_scope: &str,
    ) -> YandexResult<Tokens> {
        let app = self
            .config
            .app_with_id(client_id)
            .ok_or(YandexError::NotConfigured)?;
        let scope = source.oauth_scope().ok_or(YandexError::NotConfigured)?;
        let raw = self
            .token_request(&[
                ("grant_type", "refresh_token"),
                ("refresh_token", refresh_token),
                ("client_id", &app.client_id),
                ("client_secret", &app.client_secret),
            ])
            .await?;
        parse_tokens_with_fallback(&raw, scope, previous_scope)
    }

    /// Revokes an access token at Yandex (best effort on «Отключить»).
    pub async fn revoke(&self, client_id: &str, access_token: &str) -> YandexResult<()> {
        let app = self
            .config
            .app_with_id(client_id)
            .ok_or(YandexError::NotConfigured)?;
        let raw = self
            .send(
                Provider::OAuth,
                self.http()
                    .post(self.url(Provider::OAuth, "/revoke_token"))
                    .form(&[
                        ("access_token", access_token),
                        ("client_id", &app.client_id),
                        ("client_secret", &app.client_secret),
                    ]),
            )
            .await?;
        match raw.status {
            200 => Ok(()),
            400 | 401 => Err(YandexError::AuthorizationRevoked),
            _ => Err(YandexError::ApiUnavailable),
        }
    }

    /// The Yandex ID account behind a Metrika token (legacy `principal`: `login.yandex.ru/info`).
    pub async fn identity(&self, access_token: &str) -> YandexResult<Identity> {
        #[derive(Deserialize)]
        struct Info {
            id: Option<String>,
            login: Option<String>,
        }
        let url = format!(
            "{}/info?format=json",
            self.config.endpoints.login.trim_end_matches('/')
        );
        let raw = self
            .send(
                Provider::OAuth,
                self.http()
                    .get(url)
                    .header("Authorization", format!("OAuth {access_token}")),
            )
            .await?;
        match raw.status {
            200 => {}
            401 => return Err(YandexError::AuthorizationRevoked),
            403 => return Err(YandexError::PermissionMissing),
            429 => {
                return Err(YandexError::RateLimit {
                    retry_after: raw.retry_after.clamp(60, 3600),
                });
            }
            _ => return Err(YandexError::ApiUnavailable),
        }
        let info: Info = raw.json()?;
        match (info.id, info.login) {
            (Some(id), Some(login))
                if !id.is_empty()
                    && id.len() <= 20
                    && id.bytes().all(|b| b.is_ascii_digit())
                    && !login.is_empty()
                    && login.len() <= 100 =>
            {
                Ok(Identity { id, login })
            }
            _ => Err(YandexError::AccountIdentityRequired),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_support::client;
    use super::*;
    use wiremock::matchers::{body_string_contains, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn pkce_s256_challenge() {
        // RFC 7636 appendix B.
        let p = Pkce::from_verifier("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk".into());
        assert_eq!(p.challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        let fresh = Pkce::new();
        assert_eq!(fresh.verifier.len(), 64);
        assert_ne!(fresh.verifier, Pkce::new().verifier);
    }

    #[test]
    fn authorize_url_has_pkce_state_scope_and_redirect() {
        let y = client("https://oauth.example");
        let p = Pkce::from_verifier("v".repeat(64));
        let url = url::Url::parse(&y.authorize_url(Source::Metrika, "st4te", &p).unwrap()).unwrap();
        assert_eq!(url.path(), "/authorize");
        let q: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
        assert_eq!(q["response_type"], "code");
        assert_eq!(q["client_id"], "cid");
        assert_eq!(q["scope"], "metrika:read");
        assert_eq!(q["force_confirm"], "yes");
        assert_eq!(q["state"], "st4te");
        assert_eq!(q["code_challenge"], p.challenge);
        assert_eq!(q["code_challenge_method"], "S256");
        assert_eq!(
            q["redirect_uri"],
            "https://api.test/api/integrations/yandex/callback"
        );
        assert!(!q.contains_key("client_secret"));
        assert_eq!(
            y.authorize_url(Source::Wordstat, "s", &p),
            Err(YandexError::NotConfigured)
        );
    }

    fn raw(status: u16, body: &str) -> Raw {
        Raw {
            status,
            body: body.as_bytes().to_vec(),
            retry_after: 0,
        }
    }

    #[test]
    fn token_answers_and_scope_check() {
        let ok = r#"{"access_token":"a","refresh_token":"r","expires_in":3600,"token_type":"bearer","scope":"metrika:read"}"#;
        let t = parse_tokens(&raw(200, ok), "metrika:read").unwrap();
        assert_eq!((t.access.as_str(), t.expires_in), ("a", 3600));
        assert!(!format!("{t:?}").contains("\"a\""));
        assert_eq!(
            parse_tokens(&raw(200, ok), "direct:api"),
            Err(YandexError::PermissionMissing)
        );
        let no_scope =
            r#"{"access_token":"a","refresh_token":"r","expires_in":1,"token_type":"bearer"}"#;
        assert_eq!(
            parse_tokens(&raw(200, no_scope), "direct:api")
                .unwrap()
                .scope,
            "direct:api"
        );
        for (body, err) in [
            (
                r#"{"error":"invalid_grant"}"#,
                YandexError::AuthorizationRevoked,
            ),
            (r#"{"error":"invalid_client"}"#, YandexError::InvalidClient),
            (r#"{"error":"invalid_scope"}"#, YandexError::InvalidScope),
            (
                r#"{"error":"bad_verification_code"}"#,
                YandexError::OAuthExchangeFailed,
            ),
            ("<html>", YandexError::OAuthExchangeFailed),
        ] {
            assert_eq!(parse_tokens(&raw(400, body), "x"), Err(err));
        }
        assert_eq!(
            parse_tokens(
                &raw(
                    200,
                    r#"{"access_token":"a","expires_in":1,"token_type":"bearer"}"#
                ),
                "x"
            ),
            Err(YandexError::OAuthInvalidTokens)
        );
        assert_eq!(
            parse_tokens(
                &raw(
                    200,
                    r#"{"access_token":"a","refresh_token":"r","expires_in":0,"token_type":"bearer"}"#
                ),
                "x"
            ),
            Err(YandexError::OAuthInvalidTokens)
        );
    }

    #[tokio::test]
    async fn code_exchange_refresh_revoke_identity() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/token"))
            .and(body_string_contains("grant_type=authorization_code"))
            .and(body_string_contains("code_verifier=ver"))
            .and(body_string_contains("client_secret=csecret"))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                r#"{"access_token":"acc","refresh_token":"ref","expires_in":31536000,"token_type":"bearer","scope":"direct:api"}"#,
            ))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/token"))
            .and(body_string_contains("grant_type=refresh_token"))
            .respond_with(
                ResponseTemplate::new(400).set_body_string(r#"{"error":"invalid_grant"}"#),
            )
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/revoke_token"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"status":"ok"}"#))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/info"))
            .and(header("Authorization", "OAuth acc"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_string(r#"{"id":"1130000000000001","login":"shop-owner"}"#),
            )
            .mount(&server)
            .await;
        let y = client(&server.uri());
        let (client_id, t) = y
            .exchange_code(Source::Direct, "code1", "ver")
            .await
            .unwrap();
        assert_eq!(
            (client_id.as_str(), t.access.as_str(), t.refresh.as_str()),
            ("cid", "acc", "ref")
        );
        assert_eq!(
            y.refresh(Source::Direct, "cid", "ref").await,
            Err(YandexError::AuthorizationRevoked)
        );
        assert_eq!(
            y.refresh(Source::Direct, "unknown", "ref").await,
            Err(YandexError::NotConfigured)
        );
        y.revoke("cid", "acc").await.unwrap();
        assert_eq!(
            y.identity("acc").await.unwrap(),
            Identity {
                id: "1130000000000001".into(),
                login: "shop-owner".into()
            }
        );
        assert_eq!(y.identity("other").await, Err(YandexError::ApiUnavailable));
    }
}
