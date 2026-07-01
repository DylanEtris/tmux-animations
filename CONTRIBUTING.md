# Contributing

## Commit Message Styling

This repo adheres to [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/),
so try to follow that spec where possible.

## Releasing

1. Update the version in [Cargo.toml](Cargo.toml)
2. Add the features, fixes, and breaking changes to the [CHANGELOG.md](CHANGELOG.md)
3. Tag the release commit with vX.X.X
4. Make sure that `cargo publish --dry-run` succeeds
5. Run the final `cargo publish`
