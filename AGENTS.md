# AGENTS.md — `diting-protocol`

## 1. Repository Role
- Single source of truth for the **Agent ↔ Server wire protocol** (`NodeMeta`, `NodeMetric`, `AgentEvent`, `WireFrame`, and later `ConfigSync` / `ServerCommand`).
- Architecture & protocol specs live in the sibling repository `../diting-docs/design/03_protocol_and_transport.md`.

## 2. Hard Boundaries & Non-Goals
- **Dependencies**: ONLY `serde` and `serde_json` are permitted in `[dependencies]`.
- **Forbidden dependencies**: NEVER add `tokio`, `axum`, `rusqlite`, `rustls`, `ts-rs`, or any runtime/HTTP/DB crate.
- **Forbidden models**: NEVER place Public/Admin Web HTTP DTOs, billing models, or UI types here; those belong exclusively in `diting/src/http/dto.rs`.
- **Zero `unwrap()`** in non-test code.

## 3. Wire Compatibility & Serialization Rules
- All dynamic and capacity numeric fields in `NodeMetric` MUST be `Option<T>` with `#[serde(skip_serializing_if = "Option::is_none")]`. Missing readings MUST serialize as omitted (`None`), never `0`.
- `NodeMetric` carries both `used` and `total` fields (`cpu_cores`, `mem_total`, `swap_total`, `disk_total`) in the same frame for self-contained consistency.
- Typical core `NodeMetric` compact JSON size MUST remain `<= 320` bytes.
- Every protocol change MUST update/add JSON contract test vectors under `spec/` and verify round-trip serialization.

## 4. Verification Commands
Run all three locally before committing:
```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## 5. Git & Release Workflow
- Local `dev` branch for small verified step-by-step commits (do not push per step); squash-merge into `main` and push only when a major feature or Sprint completes (with explicit user confirmation).
- Downstream repos (`diting-agent`, `diting`) MUST pin a semantic Git Tag (`v0.x.y`), never `branch = "main"`.
- Cross-repo local development uses an untracked `.cargo/config.toml` `[patch]` in the downstream repo; never commit local paths into `Cargo.toml`.
