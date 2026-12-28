# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [v2.1.0] - 2026-12-28
### :sparkles: New Features
- [`0cc46ca`](https://github.com/miguelandres/dotfiles-rs/commit/0cc46ca0a7a54e4fa3a4e490333196ef99a8475d) - add generate-script subcommand to emit POSIX shell scripts *(commit by [@miguelandres](https://github.com/miguelandres))*

### :recycle: Refactors
- [`82669df`](https://github.com/miguelandres/dotfiles-rs/commit/82669df90dc418b8e9de7ab933c219c2188a9873) - apply idiomatic Rust improvements including boxing YAML types and simplifying iterator usage *(commit by [@miguelandres](https://github.com/miguelandres))*
- [`498a978`](https://github.com/miguelandres/dotfiles-rs/commit/498a9788fc1d99dc8ebc78eb4f01dffec75bec3d) - box StrictYaml in error type, resolve clippy warnings, and check Cargo.toml changes in pre-commit *(commit by [@miguelandres](https://github.com/miguelandres))*

### :wrench: Chores
- [`889a73e`](https://github.com/miguelandres/dotfiles-rs/commit/889a73e544d004dc39c2d646bf02dca1d388ac7d) - configure cargo clippy hook to deny warnings and fail pre-commit *(commit by [@miguelandres](https://github.com/miguelandres))*


## [v2.0.0] - 2026-06-15
### :sparkles: New Features
- [`da88ee4`](https://github.com/miguelandres/dotfiles-rs/commit/da88ee46b9323e83df6a3c06ecc3d95e57975d06) - add automated changelog generation to nightly release workflow *(commit by [@miguelandres](https://github.com/miguelandres))*

### :bug: Bug Fixes
- [`d1743e0`](https://github.com/miguelandres/dotfiles-rs/commit/d1743e07e0dc6ff96ac68a15302305dc0c5dbaf7) - **ci**: run release action before changelog generator to ensure tag exists *(commit by [@miguelandres](https://github.com/miguelandres))*

### :recycle: Refactors
- [`296ec12`](https://github.com/miguelandres/dotfiles-rs/commit/296ec12a540b6daee5d2bf341cc4285cb0755f11) - clean up Action trait, deprecate 'directives', and bump crate versions to 2.0.0 *(PR [#46](https://github.com/miguelandres/dotfiles-rs/pull/46) by [@miguelandres](https://github.com/miguelandres))*

### :wrench: Chores
- [`8076dc8`](https://github.com/miguelandres/dotfiles-rs/commit/8076dc85473f27f5a592f277f1f8ad19c8be6646) - update GitHub Actions to latest versions and simplify build job naming *(commit by [@miguelandres](https://github.com/miguelandres))*


## [nightly-2026-06-15] - 2026-06-15
### :sparkles: New Features
- [`da88ee4`](https://github.com/miguelandres/dotfiles-rs/commit/da88ee46b9323e83df6a3c06ecc3d95e57975d06) - add automated changelog generation to nightly release workflow *(commit by [@miguelandres](https://github.com/miguelandres))*

### :bug: Bug Fixes
- [`d1743e0`](https://github.com/miguelandres/dotfiles-rs/commit/d1743e07e0dc6ff96ac68a15302305dc0c5dbaf7) - **ci**: run release action before changelog generator to ensure tag exists *(commit by [@miguelandres](https://github.com/miguelandres))*

### :wrench: Chores
- [`8076dc8`](https://github.com/miguelandres/dotfiles-rs/commit/8076dc85473f27f5a592f277f1f8ad19c8be6646) - update GitHub Actions to latest versions and simplify build job naming *(commit by [@miguelandres](https://github.com/miguelandres))*

[nightly-2026-06-15]: https://github.com/miguelandres/dotfiles-rs/compare/nightly-2026-06-14...nightly-2026-06-15
[v2.0.0]: https://github.com/miguelandres/dotfiles-rs/compare/nightly-2026-06-14...v2.0.0
[v2.1.0]: https://github.com/miguelandres/dotfiles-rs/compare/v2.0.0...v2.1.0
