//! Async client for the leekwars.com API.
//!
//! - **Authentication**: an optional [`Token`] sent as `Authorization: Bearer …`. The token is
//!   never logged: its `Debug` output is redacted and it is not part of any error.
//! - **Rate limiting**: requests are spaced (5 per second by default), across all clones of a
//!   [`Client`].
//! - **Cache**: GET responses can be cached on disk ([`CachePolicy`]); writes never are.
//! - **Typed endpoints**: game data ([`leekwars_data`]), fights ([`leekwars_fightlog`]), the
//!   account ([`Farmer`] and its inventory, [`PrivateLeek`], [`AiTree`], histories, saved
//!   loadouts, the market) and the session login ([`Client::login`]); any other endpoint
//!   through [`Client::get`] / [`Client::post_form`] / [`Client::send_form`].
//!
//! ```no_run
//! # async fn demo() -> Result<(), leekwars_api::ApiError> {
//! use leekwars_api::{CachePolicy, Client};
//!
//! let client = Client::builder().cache_dir("cache/api").build()?;
//! let fight = client.fight(55104284, CachePolicy::Prefer).await?;
//! println!("{} actions", fight.record.data.actions.len());
//! # Ok(()) }
//! ```
//!
//! Account writes ([`Client::post_form`], [`Client::send_form`]) are sent as asked: enforcing dry runs and
//! confirmations is the caller's job (the manager's plan → confirm model).
//!
//! Unofficial: not affiliated with Leek Wars.

mod account;
mod cache;
mod client;
mod endpoints;
mod error;
mod limiter;
mod token;

pub use account::{
    AiFile, AiSource, AiTree, Equipped, Farmer, FarmerLeek, FightSummary, LoadoutComponent, Login,
    MarketItem, OwnedItem, PrivateLeek, ReadMany, SavedLoadout,
};
pub use cache::CachePolicy;
pub use client::{Client, ClientBuilder, DEFAULT_BASE_URL, Method};
pub use endpoints::{Fight, GameDataResponse};
pub use error::ApiError;
pub use token::Token;
