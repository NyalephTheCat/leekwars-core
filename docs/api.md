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
  client; configurable with `min_interval`.
- **Cache** (GET only, opt-in with `cache_dir`): one file per URL, the file time is the fetch
  time. `CachePolicy::Bypass` (no cache), `Refresh` (fetch and store), `Prefer` (cached if
  any), `MaxAge(d)`. Use one directory per account.
- **Errors**: `{"error": "…"}` answers (any status) become `ApiError::Api`; other failures
  `Http`, `Network`, `Json`, `Data`, `Cache`.
- **Writes**: `post_form` sends what it is given. Confirming account writes is the caller's
  job (the manager's plan → confirm model).

## Typed endpoints

| Method | Endpoint | Returns |
|---|---|---|
| `game_data` | `data/get-all` | `GameData` + verbatim body |
| `services` | `service/get-all` | verbatim body |
| `fight` | `fight/get/<id>` | `FightRecord` + verbatim body |
| `whoami` | `farmer/get-from-token` | JSON |

Any other endpoint: `get::<T>(path, policy)`, `get_bytes`, `post_form::<T>(path, form)`.
