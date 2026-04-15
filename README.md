# Sequencer

Sequencer for Starknet, currently in development.

## Project Layout

Each component is split across three crates:

- `apollo_<component>` — the component's logic
- `apollo_<component>_config` — configuration types
- `apollo_<component>_types` — shared request/response types and traits

Persistent state lives in Apollo storage (MDBX) for sync, batcher, and class
manager, and in RocksDB with Patricia merkle trees for state commitment.

## Development

Run [the dependencies script](scripts/dependencies.sh) to setup your environment.

## Testing

Type-check a single package quickly during iteration:

```bash
cargo check -p <package>
```

Build and run tests for a specific package (deterministic seed keeps fixtures stable):

```bash
cargo build -p <package>
SEED=0 cargo test -p <package>
```

Run the full pre-merge checks against changed files:

```bash
python scripts/run_tests.py --command clippy --changes_only --commit_id HEAD
python scripts/run_tests.py --command integration --changes_only --include_dependencies --commit_id HEAD
```

## Formatting

Rustfmt enforces a repository-specific style. Run it before committing:

```bash
unset CI && scripts/rust_fmt.sh
```
