# API client

`leekwars_api::Client` is an async (tokio, reqwest) client for `https://leekwars.com/api/`.

```rust,ignore
let client = Client::builder()
    .token(Token::from_env(None).expect("LEEKWARS_TOKEN"))
    .cache_dir(".cache/api/default")
    .build()?;
let me = client.whoami().await?;
```

## Behaviour

- **Token**: `Authorization: Bearer <token>`. `Token::from_env(None)` reads `LEEKWARS_TOKEN`,
  `Token::from_env(Some("alt"))` reads `LEEKWARS_TOKEN_ALT`. The token is redacted in `Debug`
  and `Display` and never part of an error.
- **Rate limit**: request starts are spaced by 200 ms (5 per second) across all clones of a
  client; configurable with `min_interval`. `Client::with_token` makes a client for another
  credential (another account, a session) sharing the same limiter. A `429` answer
  (`{"error":"rate_limit","limit":5,"retry_after":1}`) is retried up to 3 times after
  `retry_after` seconds (at most 10 s): the server did not execute the request, so this is
  safe for writes too.
- **Cache** (GET only, opt-in with `cache_dir`): one file per URL, the file time is the fetch
  time. `CachePolicy::Bypass` (no cache), `Refresh` (fetch and store), `Prefer` (cached if
  any), `MaxAge(d)`. Use one directory per account.
- **Errors**: `{"error": "…"}` answers (any status) become `ApiError::Api`; other failures
  `Http`, `Network`, `Json`, `Data`, `Cache`.
- **Writes**: `post_form` and `send_form(Method::{Post, Put, Delete}, …)` send what they are
  given (form-encoded; values the API types as `json` are passed as JSON text). Confirming account writes is the caller's
  job (the manager's plan → confirm model).

## Typed endpoints

| Method | Endpoint | Returns |
|---|---|---|
| `game_data` | `data/get-all` | `GameData` + verbatim body |
| `services` | `service/get-all` | verbatim body |
| `fight` | `fight/get/<id>` | `FightRecord` + verbatim body |
| `whoami` | `farmer/get-from-token` | JSON |
| `farmer` | `farmer/get-from-token` | `Farmer`: habs, crystals, leeks, every inventory list (weapons, chips, potions, hats, pomps, resources, components, alterations, schemes, fight packs; unequipped copies only), AI tree, recent fights |
| `leek_private` | `leek/get-private/<id>` | `PrivateLeek`: equipment with inventory ids, characteristics, AI, recent fights |
| `ai_tree` | `ai/get-farmer-tree` | `AiTree`: files and folders by path, AI path per leek |
| `ai_read_many` | `ai/read-many` (POST, read) | `ReadMany`: path and code per file |
| `leek_history`, `farmer_history` | `history/get-{leek,farmer}-history/<id>` | `Vec<FightSummary>` |
| `loadouts` | `loadout/get-all` | `Vec<SavedLoadout>` |
| `market_items` | `market/get-item-templates` | `Vec<MarketItem>` with prices |
| `login` | `farmer/login-token` (POST `login`, `password`, optional 2FA `code`) | `Login`: session `Token` (redacted) and the farmer |
| `disconnect` | `farmer/disconnect` (POST) | ends the client's session |

Typed responses keep the fields they do not model in `other`, so serialising them gives the
object as received. `Token::secret` exposes a token only to hand it to a credential store.

Any other endpoint: `get::<T>(path, policy)`, `get_bytes`, `post_form::<T>(path, form)`.
