# cargo-xtask

This crate implements the `cargo xtask` pattern to automate solution initialisation and routing synchronisation for the `everybody-codes` workspace.

## Configuration

The command alias is configured in `.cargo/config.toml`:
```toml
[alias]
xtask = "run --package xtask --"
```

## Commands

### 1. Synchronise Solutions (Sync Mode)
To scan the workspace for existing solutions, regenerate the dependency lists in `common/router/Cargo.toml`, and rebuild the match-arm routing table in `common/router/src/lib.rs`:

```bash
cargo xtask
```

### 2. Initialise a New Solution (Init Mode)
To initialise a new solution crate for a specific event and quest:

```bash
cargo xtask <EVENT_OR_STORY> <QUEST>
```

Example:
```bash
cargo xtask 2024 1
```

This command will:
1. Create a new directory structure under `<EVENT_OR_STORY>/<QUEST>/src`.
2. Generate the package's `Cargo.toml`.
3. Generate the solution entry points inside `<EVENT_OR_STORY>/<QUEST>/src/lib.rs` using an embedded solution template.
4. Automatically register `"<EVENT_OR_STORY>/*"` in the workspace root `Cargo.toml`'s members list if not already present.
5. Automatically trigger **Sync Mode** to compile and route the new quest.
