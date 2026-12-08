use thiserror::Error;

/// Errors raised while turning a raw snapshot into [`GameData`](crate::GameData).
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum DataError {
    /// The JSON does not match the expected `data/get-all` shape.
    #[error("invalid game data JSON: {0}")]
    Json(#[from] serde_json::Error),
    /// A table key is not a valid id.
    #[error("table `{table}`: key `{key}` is not a valid id")]
    InvalidKey {
        /// Table name.
        table: &'static str,
        /// Offending key.
        key: String,
    },
    /// A table key differs from the `id` field of its entry.
    #[error("table `{table}`: key `{key}` holds an entry with id {id}")]
    KeyMismatch {
        /// Table name.
        table: &'static str,
        /// Key in the table.
        key: String,
        /// `id` field of the entry.
        id: u32,
    },
    /// A characteristic name is not known (a game update added one?).
    #[error("{context}: unknown characteristic `{name}`")]
    UnknownStat {
        /// Where it was found.
        context: String,
        /// The name.
        name: String,
    },
}
