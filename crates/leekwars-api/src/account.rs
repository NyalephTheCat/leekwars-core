//! Typed account endpoints: the farmer and its inventory, leeks, AI files, fight history,
//! saved loadouts, the market's catalogue, and the session login.
//!
//! Every type keeps the fields it does not model in `other` (serialising it back gives the
//! object as received), so a game update never drops data.

use std::collections::BTreeMap;

use leekwars_data::Stat;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::cache::CachePolicy;
use crate::client::Client;
use crate::error::ApiError;
use crate::token::Token;

/// A stack of identical items a farmer owns (`farmer.weapons[]`, `farmer.potions[]`, …).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OwnedItem {
    /// Inventory id: what endpoints acting on an owned item take (`potion_id`,
    /// `component_id`, …).
    pub id: u64,
    /// Item template (the item id of the game data).
    pub template: i32,
    /// Copies in the stack.
    #[serde(default = "one")]
    pub quantity: u32,
    /// Everything else (`time`, a component's alteration `stats`, a hat's `level`…).
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

fn one() -> u32 {
    1
}

/// A leek as listed in the farmer (`farmer.leeks`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FarmerLeek {
    /// Leek id.
    pub id: u64,
    /// Name.
    pub name: String,
    /// Level.
    pub level: u16,
    /// Unspent capital.
    #[serde(default)]
    pub capital: u32,
    /// Talent.
    #[serde(default)]
    pub talent: i32,
    /// Path of its AI, if any.
    #[serde(default)]
    pub ai_path: Option<String>,
    /// Everything else (characteristics, appearance…).
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

/// A fight in a history (`farmer.fight_history[]`, `history/get-*-history`, a leek's
/// `fights`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FightSummary {
    /// Fight id.
    pub id: u64,
    /// Status (2: finished).
    #[serde(default)]
    pub status: i32,
    /// Start time (Unix seconds).
    #[serde(default)]
    pub date: i64,
    /// Fight type code.
    #[serde(rename = "type", default)]
    pub kind: i32,
    /// Fight context code.
    #[serde(default)]
    pub context: i32,
    /// Everything else (sides, winner, result…).
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

impl FightSummary {
    /// Status of a finished fight.
    pub const FINISHED: i32 = 2;

    /// Whether the fight is over (its record is final).
    pub fn is_finished(&self) -> bool {
        self.status == Self::FINISHED
    }
}

/// An AI file of the farmer's tree.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AiFile {
    /// Path (`"folder/file.ls"`).
    pub path: String,
    /// Modification time (Unix milliseconds).
    #[serde(default)]
    pub mtime: i64,
    /// Whether it compiles.
    #[serde(default)]
    pub valid: bool,
    /// LeekScript version.
    #[serde(default)]
    pub version: i32,
    /// Everything else (`strict`, `entrypoint`, sizes…).
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

/// The farmer's AI tree (`ai/get-farmer-tree`, or `farmer.ai_tree`). Folders and files are
/// identified by path; there are no folder ids.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AiTree {
    /// Files.
    #[serde(default)]
    pub files: Vec<AiFile>,
    /// Folder paths.
    #[serde(default)]
    pub folders: Vec<String>,
    /// Deleted files.
    #[serde(default)]
    pub bin: Vec<Value>,
    /// AI path of each leek, by leek id.
    #[serde(default)]
    pub leek_ais: BTreeMap<String, String>,
    /// Everything else.
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

/// The farmer owning the token (`farmer/get-from-token`, the `farmer` object).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Farmer {
    /// Farmer id.
    pub id: u64,
    /// Name.
    pub name: String,
    /// Habs.
    #[serde(default)]
    pub habs: u64,
    /// Crystals.
    #[serde(default)]
    pub crystals: u64,
    /// Leeks by id.
    #[serde(default)]
    pub leeks: BTreeMap<String, FarmerLeek>,
    /// Weapons not equipped.
    #[serde(default)]
    pub weapons: Vec<OwnedItem>,
    /// Chips not equipped.
    #[serde(default)]
    pub chips: Vec<OwnedItem>,
    /// Potions (restat potions, admin restat potions, clovers…).
    #[serde(default)]
    pub potions: Vec<OwnedItem>,
    /// Hats.
    #[serde(default)]
    pub hats: Vec<OwnedItem>,
    /// Pomps.
    #[serde(default)]
    pub pomps: Vec<OwnedItem>,
    /// Resources (crafting materials).
    #[serde(default)]
    pub resources: Vec<OwnedItem>,
    /// Components not equipped.
    #[serde(default)]
    pub components: Vec<OwnedItem>,
    /// Alteration items (vitamins, alloys, boosters).
    #[serde(default)]
    pub alterations: Vec<OwnedItem>,
    /// Crafting schemes.
    #[serde(default)]
    pub schemes: Vec<OwnedItem>,
    /// Fight packs.
    #[serde(default)]
    pub fight_packs: Vec<OwnedItem>,
    /// AI tree.
    #[serde(default)]
    pub ai_tree: Option<AiTree>,
    /// Recent fights.
    #[serde(default)]
    pub fight_history: Vec<FightSummary>,
    /// Everything else.
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

impl Farmer {
    /// Every owned stack, with the inventory list it is in (`"weapons"`, `"potions"`, …).
    pub fn inventory(&self) -> impl Iterator<Item = (&'static str, &OwnedItem)> + '_ {
        [
            ("weapons", &self.weapons),
            ("chips", &self.chips),
            ("potions", &self.potions),
            ("hats", &self.hats),
            ("pomps", &self.pomps),
            ("resources", &self.resources),
            ("components", &self.components),
            ("alterations", &self.alterations),
            ("schemes", &self.schemes),
            ("fight_packs", &self.fight_packs),
        ]
        .into_iter()
        .flat_map(|(list, items)| items.iter().map(move |i| (list, i)))
    }
}

#[derive(Deserialize)]
struct FarmerResponse {
    farmer: Farmer,
}

/// An equipped item (`{id, template}`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Equipped {
    /// Inventory id of the copy.
    pub id: u64,
    /// Item template.
    pub template: i32,
    /// Everything else (a component's alteration `stats`…).
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

/// A leek seen by its owner (`leek/get-private/<id>`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PrivateLeek {
    /// Leek id.
    pub id: u64,
    /// Name.
    pub name: String,
    /// Level.
    pub level: u16,
    /// Unspent capital.
    #[serde(default)]
    pub capital: u32,
    /// Talent.
    #[serde(default)]
    pub talent: i32,
    /// Weapons.
    #[serde(default)]
    pub weapons: Vec<Equipped>,
    /// Chips.
    #[serde(default)]
    pub chips: Vec<Equipped>,
    /// Components by slot (`null` for an empty slot).
    #[serde(default)]
    pub components: Vec<Option<Equipped>>,
    /// Recent fights.
    #[serde(default)]
    pub fights: Vec<FightSummary>,
    /// Everything else: characteristics (`life` = base plus capital, `total_life` with the
    /// components), the AI, appearance…
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

impl PrivateLeek {
    /// The characteristic without components (base and capital), as published.
    pub fn stat(&self, stat: Stat) -> Option<i64> {
        self.other.get(stat.api_name()).and_then(Value::as_i64)
    }

    /// The characteristic with the components (`total_<stat>`), as published.
    pub fn total(&self, stat: Stat) -> Option<i64> {
        self.other
            .get(&format!("total_{}", stat.api_name()))
            .and_then(Value::as_i64)
    }

    /// Path of its AI, if any.
    pub fn ai_path(&self) -> Option<&str> {
        self.other.get("ai")?.get("path")?.as_str()
    }

    /// The leek as received.
    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }
}

#[derive(Deserialize)]
struct HistoryResponse {
    #[serde(default)]
    fights: Vec<FightSummary>,
}

/// A source file read from the account (`ai/read-many`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiSource {
    /// Path.
    pub path: String,
    /// Source code.
    pub code: String,
}

/// `ai/read-many`: the files read, and the paths not read in this call.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReadMany {
    /// Files read.
    #[serde(default)]
    pub files: Vec<AiSource>,
    /// Paths that could not be read.
    #[serde(default)]
    pub skipped: Vec<Value>,
    /// Paths left for another call (size limit).
    #[serde(default)]
    pub remaining: Vec<Value>,
}

/// A component of a saved loadout.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LoadoutComponent {
    /// Slot (0 to 7).
    pub index: u8,
    /// Item template.
    pub template: i32,
    /// Alteration deltas of the instance, if any.
    #[serde(default)]
    pub stats: Option<BTreeMap<String, i32>>,
}

/// A loadout saved on the account (`loadout/get-all`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedLoadout {
    /// Set id.
    pub id: u64,
    /// Name.
    pub name: String,
    /// Weapon templates.
    #[serde(default)]
    pub weapons: Vec<i32>,
    /// Forgotten weapon templates.
    #[serde(default)]
    pub forgotten_weapons: Vec<i32>,
    /// Chip templates.
    #[serde(default)]
    pub chips: Vec<i32>,
    /// Components.
    #[serde(default)]
    pub components: Vec<LoadoutComponent>,
    /// Capital per characteristic.
    #[serde(default)]
    pub stats: BTreeMap<String, u32>,
    /// Everything else.
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

#[derive(Deserialize)]
struct LoadoutsResponse {
    #[serde(default)]
    loadouts: Vec<SavedLoadout>,
}

/// An item as the market lists it (`market/get-item-templates`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MarketItem {
    /// Item id.
    pub id: i32,
    /// Item type code (1 weapon, 2 chip, 3 potion, 4 hat, 5 pomp, 6 fight pack, 7 resource,
    /// 8 component, 9 scheme, 10 alteration).
    #[serde(rename = "type")]
    pub kind: u8,
    /// Name.
    pub name: String,
    /// Level.
    #[serde(default)]
    pub level: u16,
    /// Price in habs.
    #[serde(default)]
    pub price: Option<u64>,
    /// Price in crystals.
    #[serde(default)]
    pub crystals: Option<u64>,
    /// Sold for habs.
    #[serde(default)]
    pub buyable: bool,
    /// Sold for crystals.
    #[serde(default)]
    pub buyable_crystals: bool,
    /// Everything else (`sell_price`, counts owned…).
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

#[derive(Deserialize)]
struct MarketResponse {
    items: Items,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Items {
    List(Vec<MarketItem>),
    Map(BTreeMap<String, MarketItem>),
}

/// A logged-in session (`farmer/login-token`).
#[derive(Clone, Debug)]
pub struct Login {
    /// The session token (sent as `Authorization: Bearer`). Redacted in `Debug`.
    pub token: Token,
    /// The farmer, as returned.
    pub farmer: Value,
}

#[derive(Deserialize)]
struct LoginResponse {
    token: String,
    #[serde(default)]
    farmer: Value,
}

impl Client {
    /// The farmer owning the token, typed (`farmer/get-from-token`). Never cached.
    pub async fn farmer(&self) -> Result<Farmer, ApiError> {
        let r: FarmerResponse = self
            .get("farmer/get-from-token", CachePolicy::Bypass)
            .await?;
        Ok(r.farmer)
    }

    /// One of the farmer's leeks with its equipment and invested characteristics
    /// (`leek/get-private/<id>`).
    pub async fn leek_private(
        &self,
        id: u64,
        policy: CachePolicy,
    ) -> Result<PrivateLeek, ApiError> {
        self.get(&format!("leek/get-private/{id}"), policy).await
    }

    /// The farmer's AI tree (`ai/get-farmer-tree`). Never cached.
    pub async fn ai_tree(&self) -> Result<AiTree, ApiError> {
        self.get("ai/get-farmer-tree", CachePolicy::Bypass).await
    }

    /// Reads AI files by path (`ai/read-many`, a read sent as `POST`). Paths the server
    /// leaves for later are in [`ReadMany::remaining`].
    pub async fn ai_read_many(&self, paths: &[&str]) -> Result<ReadMany, ApiError> {
        let paths = serde_json::to_string(paths).unwrap_or_else(|_| "[]".to_owned());
        self.post_form("ai/read-many", &[("paths", paths.as_str())])
            .await
    }

    /// A leek's fight history (`history/get-leek-history/<id>`).
    pub async fn leek_history(
        &self,
        id: u64,
        policy: CachePolicy,
    ) -> Result<Vec<FightSummary>, ApiError> {
        let r: HistoryResponse = self
            .get(&format!("history/get-leek-history/{id}"), policy)
            .await?;
        Ok(r.fights)
    }

    /// A farmer's fight history (`history/get-farmer-history/<id>`).
    pub async fn farmer_history(
        &self,
        id: u64,
        policy: CachePolicy,
    ) -> Result<Vec<FightSummary>, ApiError> {
        let r: HistoryResponse = self
            .get(&format!("history/get-farmer-history/{id}"), policy)
            .await?;
        Ok(r.fights)
    }

    /// Loadouts saved on the account (`loadout/get-all`). Never cached.
    pub async fn loadouts(&self) -> Result<Vec<SavedLoadout>, ApiError> {
        let r: LoadoutsResponse = self.get("loadout/get-all", CachePolicy::Bypass).await?;
        Ok(r.loadouts)
    }

    /// The market's catalogue with prices (`market/get-item-templates`).
    pub async fn market_items(&self, policy: CachePolicy) -> Result<Vec<MarketItem>, ApiError> {
        let r: MarketResponse = self.get("market/get-item-templates", policy).await?;
        Ok(match r.items {
            Items::List(items) => items,
            Items::Map(items) => items.into_values().collect(),
        })
    }

    /// Logs in with a login and password (`farmer/login-token`) and returns the session
    /// token. `code` is the two-factor code, if the account has 2FA (the first attempt
    /// without it fails with the API error `two_factor_required`). The password is sent once
    /// and not kept.
    pub async fn login(
        &self,
        login: &str,
        password: &str,
        code: Option<&str>,
    ) -> Result<Login, ApiError> {
        let mut form = vec![("login", login), ("password", password)];
        if let Some(code) = code {
            form.push(("code", code));
        }
        let r: LoginResponse = self.post_form("farmer/login-token", &form).await?;
        Ok(Login {
            token: Token::new(r.token),
            farmer: r.farmer,
        })
    }

    /// Ends the session of this client's token (`farmer/disconnect`).
    pub async fn disconnect(&self) -> Result<(), ApiError> {
        let _: Value = self.post_form("farmer/disconnect", &[]).await?;
        Ok(())
    }
}
