use std::path::PathBuf;

use thiserror::Error;

/// Errors of the API client. None of them contains the token.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ApiError {
    /// The server answered with an error message (`{"error": "…"}`).
    #[error("{path}: API error `{error}` (HTTP {status})")]
    Api {
        /// Endpoint path.
        path: String,
        /// HTTP status.
        status: u16,
        /// The API's error code.
        error: String,
    },
    /// The server answered with a non-success status and no error message.
    #[error("{path}: HTTP {status}: {body}")]
    Http {
        /// Endpoint path.
        path: String,
        /// HTTP status.
        status: u16,
        /// Start of the response body.
        body: String,
    },
    /// The request could not be sent or the response not received.
    #[error("{path}: {source}")]
    Network {
        /// Endpoint path.
        path: String,
        /// Cause.
        source: reqwest::Error,
    },
    /// The response is not the expected JSON.
    #[error("{path}: unexpected response: {source}")]
    Json {
        /// Endpoint path.
        path: String,
        /// Cause.
        source: serde_json::Error,
    },
    /// Game data could not be modelled.
    #[error("{path}: {source}")]
    Data {
        /// Endpoint path.
        path: String,
        /// Cause.
        source: leekwars_data::DataError,
    },
    /// The response cache could not be read or written.
    #[error("cache {path}: {source}")]
    Cache {
        /// Cache file.
        path: PathBuf,
        /// Cause.
        source: std::io::Error,
    },
    /// The client could not be built.
    #[error("client setup: {0}")]
    Setup(String),
}
