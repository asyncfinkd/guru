//! Typed HTTP client for the GURU API. The browser owns its HttpOnly session
//! cookie. Requests use credentialed fetch even across frontend/API origins.
//!
//! Dropping an in-flight future cancels local observation of its result. On
//! WASM reqwest aborts the underlying fetch; an already committed mutation may
//! still have succeeded, so callers must reconcile persisted versions.

mod operations;

pub use guru_contracts as contracts;

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use guru_contracts::ErrorBody;
use reqwest::{Client, Method, RequestBuilder, Response, header};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
use url::Url;

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ApiError {
    #[error("invalid API origin")]
    InvalidOrigin,
    #[error("request transport failed: {message}")]
    Transport { message: String },
    #[error("request serialization failed: {message}")]
    Encode { message: String },
    #[error("HTTP {status}")]
    Http {
        status: u16,
        body: Option<Box<ErrorBody>>,
        /// The Retry-After header when exposed by the server, including HTTP dates.
        retry_after: Option<String>,
    },
    #[error("unexpected successful status {actual}; expected {expected}")]
    UnexpectedStatus { expected: u16, actual: u16 },
    #[error("response decoding failed (HTTP {status}): {message}")]
    Decode { status: u16, message: String },
}

impl ApiError {
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Http { status, .. } | Self::Decode { status, .. } => Some(*status),
            Self::UnexpectedStatus { actual, .. } => Some(*actual),
            _ => None,
        }
    }

    pub fn body(&self) -> Option<&ErrorBody> {
        match self {
            Self::Http { body, .. } => body.as_deref(),
            _ => None,
        }
    }

    pub fn code(&self) -> Option<&str> {
        self.body().map(|body| body.error.code.as_str())
    }

    /// Human-readable server message. Generic transport/decoding errors should
    /// use the UI's translated fallback, as the React frontend does.
    pub fn server_message(&self) -> Option<&str> {
        self.body().map(|body| body.error.message.as_str())
    }

    pub fn details(&self) -> Option<&Value> {
        self.body()?.error.details.as_ref()
    }

    /// Retry delays already returned in the existing JSON error details take
    /// precedence, including when a cross-origin browser cannot read headers.
    pub fn retry_after_seconds(&self) -> Option<u64> {
        if let Some(seconds) = self
            .details()
            .and_then(|details| details.get("retry_after"))
            .and_then(Value::as_u64)
        {
            return Some(seconds);
        }
        match self {
            Self::Http { retry_after, .. } => retry_after.as_deref()?.parse().ok(),
            _ => None,
        }
    }

    pub fn is_unauthenticated(&self) -> bool {
        self.status() == Some(401)
    }
}

/// An existing JSON download keeps its exact server bytes as well as the
/// typed envelope used by the UI. Content-Disposition is optional because the
/// browser may not expose it on a credentialed cross-origin response.
#[derive(Debug, Clone, PartialEq)]
pub struct JsonAttachment<T> {
    pub bytes: Vec<u8>,
    pub content_disposition: Option<String>,
    pub data: T,
}

/// A file the server answers as it is: a CSV download or a stored image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileResponse {
    pub bytes: Vec<u8>,
    pub content_type: Option<String>,
}

/// One API origin and session transport. Clone for use by query functions; the
/// native cookie jar and browser's cookie store are shared across clones.
#[derive(Clone)]
pub struct ApiClient {
    origin: Url,
    http: Client,
    mutations: Arc<AtomicUsize>,
}

struct InFlightMutation<'a>(&'a AtomicUsize);

impl Drop for InFlightMutation<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

impl ApiClient {
    pub fn new(origin: &str) -> Result<Self, ApiError> {
        let origin = Url::parse(origin).map_err(|_| ApiError::InvalidOrigin)?;
        if !matches!(origin.scheme(), "http" | "https")
            || origin.host_str().is_none()
            || !origin.username().is_empty()
            || origin.password().is_some()
            || origin.path() != "/"
            || origin.query().is_some()
            || origin.fragment().is_some()
        {
            return Err(ApiError::InvalidOrigin);
        }
        let builder = Client::builder();
        #[cfg(not(target_arch = "wasm32"))]
        let builder = builder
            .cookie_store(true)
            .redirect(reqwest::redirect::Policy::none());
        let http = builder.build().map_err(transport)?;
        Ok(Self {
            origin,
            http,
            mutations: Arc::new(AtomicUsize::new(0)),
        })
    }

    /// Runtime origin supplied by the frontend's AppConfig or the local proxy.
    pub fn origin(&self) -> &Url {
        &self.origin
    }

    /// Includes mutations sent by any clone of this client, until their
    /// response is consumed or the request is cancelled.
    pub fn has_pending_mutations(&self) -> bool {
        self.mutations.load(Ordering::Relaxed) != 0
    }

    fn url(&self, segments: &[&str]) -> Result<Url, ApiError> {
        let mut url = self.origin.clone();
        url.path_segments_mut()
            .map_err(|_| ApiError::InvalidOrigin)?
            .clear()
            .extend(segments);
        Ok(url)
    }

    fn request(&self, method: Method, url: Url) -> RequestBuilder {
        let request = self
            .http
            .request(method, url)
            .header(header::ACCEPT, "application/json");
        #[cfg(target_arch = "wasm32")]
        let request = request.fetch_credentials_include();
        request
    }

    fn json_body<T: Serialize + ?Sized>(
        &self,
        request: RequestBuilder,
        body: &T,
    ) -> Result<RequestBuilder, ApiError> {
        let bytes = serde_json::to_vec(body).map_err(|error| ApiError::Encode {
            message: error.to_string(),
        })?;
        Ok(request
            .header(header::CONTENT_TYPE, "application/json")
            .body(bytes))
    }

    /// A file sent as the raw request body, as the React frontend does.
    fn bytes_body(&self, request: RequestBuilder, body: Vec<u8>) -> RequestBuilder {
        request
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .body(body)
    }

    async fn response(
        &self,
        request: RequestBuilder,
        expected: u16,
    ) -> Result<(Response, Option<InFlightMutation<'_>>), ApiError> {
        let (client, request) = request.build_split();
        let request = request.map_err(transport)?;
        let mutation = (!request.method().is_safe()).then(|| {
            self.mutations.fetch_add(1, Ordering::Relaxed);
            InFlightMutation(&self.mutations)
        });
        let response = client.execute(request).await.map_err(transport)?;
        let status = response.status().as_u16();
        if !response.status().is_success() {
            let retry_after = response
                .headers()
                .get(header::RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
            let body = response
                .bytes()
                .await
                .ok()
                .and_then(|bytes| serde_json::from_slice::<Box<ErrorBody>>(&bytes).ok());
            return Err(ApiError::Http {
                status,
                body,
                retry_after,
            });
        }
        if status != expected {
            return Err(ApiError::UnexpectedStatus {
                expected,
                actual: status,
            });
        }
        Ok((response, mutation))
    }

    async fn send_json<T: DeserializeOwned>(
        &self,
        request: RequestBuilder,
        expected: u16,
    ) -> Result<T, ApiError> {
        let (response, _mutation) = self.response(request, expected).await?;
        let bytes = response.bytes().await.map_err(transport)?;
        serde_json::from_slice(&bytes).map_err(|error| ApiError::Decode {
            status: expected,
            message: error.to_string(),
        })
    }

    async fn send_attachment<T: DeserializeOwned>(
        &self,
        request: RequestBuilder,
        expected: u16,
    ) -> Result<JsonAttachment<T>, ApiError> {
        let (response, _mutation) = self.response(request, expected).await?;
        let content_disposition = response
            .headers()
            .get(header::CONTENT_DISPOSITION)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let bytes = response.bytes().await.map_err(transport)?.to_vec();
        let data = serde_json::from_slice(&bytes).map_err(|error| ApiError::Decode {
            status: expected,
            message: error.to_string(),
        })?;
        Ok(JsonAttachment {
            bytes,
            content_disposition,
            data,
        })
    }

    async fn send_file(
        &self,
        request: RequestBuilder,
        expected: u16,
    ) -> Result<FileResponse, ApiError> {
        let (response, _mutation) = self.response(request, expected).await?;
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let bytes = response.bytes().await.map_err(transport)?.to_vec();
        Ok(FileResponse {
            bytes,
            content_type,
        })
    }

    /// The text is read although nothing uses it: dropping an unread answer
    /// cancels the browser's request.
    async fn send_status(&self, request: RequestBuilder, expected: u16) -> Result<(), ApiError> {
        let (response, _mutation) = self.response(request, expected).await?;
        response.bytes().await.map(drop).map_err(transport)
    }

    async fn send_empty(&self, request: RequestBuilder, expected: u16) -> Result<(), ApiError> {
        let (response, _mutation) = self.response(request, expected).await?;
        let bytes = response.bytes().await.map_err(transport)?;
        if !bytes.is_empty() {
            return Err(ApiError::Decode {
                status: expected,
                message: "expected an empty response".into(),
            });
        }
        Ok(())
    }
}

fn transport(error: reqwest::Error) -> ApiError {
    ApiError::Transport {
        message: error.without_url().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_and_path_validation() {
        let client = ApiClient::new("https://api.example.test").unwrap();
        let mut url = client.url(&["api", "слово /?%"]).unwrap();
        url.query_pairs_mut().append_pair("name", "a&b c");
        assert_eq!(
            url.as_str(),
            "https://api.example.test/api/%D1%81%D0%BB%D0%BE%D0%B2%D0%BE%20%2F%3F%25?name=a%26b+c"
        );
        for input in [
            "",
            "/api",
            "ftp://example.test/",
            "https://example.test/api",
            "https://a:b@example.test",
            "https://example.test?query",
            "https://example.test/#hash",
        ] {
            assert!(matches!(
                ApiClient::new(input),
                Err(ApiError::InvalidOrigin)
            ));
        }
    }
}
