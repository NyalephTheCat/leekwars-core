//! Typed endpoints.

use leekwars_data::GameData;
use leekwars_fightlog::FightRecord;
use serde_json::Value;

use crate::cache::CachePolicy;
use crate::client::{Client, decode};
use crate::error::ApiError;

/// `data/get-all`: the typed game data and the verbatim body (for snapshots).
#[derive(Clone, Debug)]
pub struct GameDataResponse {
    /// Typed game data.
    pub data: GameData,
    /// Verbatim response body.
    pub body: Vec<u8>,
}

/// `fight/get/<id>`: the typed record and the verbatim body (for corpora).
#[derive(Clone, Debug)]
pub struct Fight {
    /// Typed record.
    pub record: FightRecord,
    /// Verbatim response body.
    pub body: Vec<u8>,
}

impl Client {
    /// Game data (`data/get-all`). Public, no token needed.
    pub async fn game_data(&self, policy: CachePolicy) -> Result<GameDataResponse, ApiError> {
        const PATH: &str = "data/get-all";
        let body = self.get_bytes(PATH, policy).await?;
        let data = GameData::from_json(&body).map_err(|source| ApiError::Data {
            path: PATH.to_owned(),
            source,
        })?;
        Ok(GameDataResponse { data, body })
    }

    /// The API's own description of its endpoints (`service/get-all`), verbatim.
    pub async fn services(&self, policy: CachePolicy) -> Result<Vec<u8>, ApiError> {
        self.get_bytes("service/get-all", policy).await
    }

    /// A finished fight (`fight/get/<id>`).
    pub async fn fight(&self, id: u64, policy: CachePolicy) -> Result<Fight, ApiError> {
        let path = format!("fight/get/{id}");
        let body = self.get_bytes(&path, policy).await?;
        let record = decode(&path, &body)?;
        Ok(Fight { record, body })
    }

    /// The farmer owning the token (`farmer/get-from-token`), as published. Never cached.
    pub async fn whoami(&self) -> Result<Value, ApiError> {
        self.get("farmer/get-from-token", CachePolicy::Bypass).await
    }
}
