# Sequencer

Sequencer for Starknet, currently in development.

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
