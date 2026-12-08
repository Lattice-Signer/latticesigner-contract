# Contributing

1. Pick an issue (see `docs/wave-issues.md`) and ask to be assigned before starting.
2. Branch, keep the change focused, and use Conventional Commits.
3. Run before opening a pull request:

```sh
cargo fmt --all --check
bash scripts/build-wasm.sh
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

4. Write `Closes #<issue>` in the pull request description.

If you change a type or the signing context, regenerate the vectors with
`UPDATE_VECTORS=1 cargo test -p pq-account --test vectors` and open a matching
pull request in `latticesigner-sdk`.

Do not add cryptographic implementations to contract code. Never commit keys.
