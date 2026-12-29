# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [v3.0.2] - 2026-12-29
### :wrench: Chores
- [`e44c2aa`](https://github.com/miguelandres/dotfiles-rs/commit/e44c2aab5738a3f78cc04c00779d61ff511766d5) - bump workspace version to 3.0.2 *(commit by [@miguelandres](https://github.com/miguelandres))*


## [v3.0.1] - 2026-12-29
### :wrench: Chores
- [`bf2f5b1`](https://github.com/miguelandres/dotfiles-rs/commit/bf2f5b1ad202bf9ce55c688a1c1a64cd8c4e5948) - **ci**: update actions/checkout to v7 and pin get-current-time to v2 *(commit by [@miguelandres](https://github.com/miguelandres))*


## [v3.0.0] - 2026-12-29
### :sparkles: New Features
- [`2d9ac08`](https://github.com/miguelandres/dotfiles-rs/commit/2d9ac0842580ff71b2e852d4545a52f1726e0844) - make generated scripts portable zsh with relative cd navigation and header *(commit by [@miguelandres](https://github.com/miguelandres))*

### :recycle: Refactors
- [`2a10a92`](https://github.com/miguelandres/dotfiles-rs/commit/2a10a92be10fce187c73d40cf5d5b15118a5f02d) - replace KnownDirective and KnownAction with Step *(commit by [@miguelandres](https://github.com/miguelandres))*
- [`2b5094c`](https://github.com/miguelandres/dotfiles-rs/commit/2b5094c87fb844afe61e8bf8164b02eb9e71438a) - flatten single-file action modules in dotfiles_actions *(commit by [@miguelandres](https://github.com/miguelandres))*
- [`c8827ec`](https://github.com/miguelandres/dotfiles-rs/commit/c8827ece19aa25dc83854444e1ed98070287f7d6) - replace InstallCommand trait with struct and standardize getset getters *(commit by [@miguelandres](https://github.com/miguelandres))*
- [`8f7ed3d`](https://github.com/miguelandres/dotfiles-rs/commit/8f7ed3d24e76ca25523a9549b2b0f650cb3756b7) - replace untyped Settings maps with typed defaults structs *(commit by [@miguelandres](https://github.com/miguelandres))*

### :wrench: Chores
- [`15b16a1`](https://github.com/miguelandres/dotfiles-rs/commit/15b16a13d899a5838b26b9a0a42795b27e402751) - switch to stable Rust, drop unused deps and nightly features *(commit by [@miguelandres](https://github.com/miguelandres))*
- [`9e92ec7`](https://github.com/miguelandres/dotfiles-rs/commit/9e92ec79eacc2fa50c41e0f2a6dfb7195655ed15) - move inline imports to module top-level and fix clippy 1.101 lints *(commit by [@miguelandres](https://github.com/miguelandres))*
- [`cb6c95a`](https://github.com/miguelandres/dotfiles-rs/commit/cb6c95a2624639c4d116e0f51aa44df9a5715e66) - ignore .local/ directory for local notes and plans *(commit by [@miguelandres](https://github.com/miguelandres))*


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
[v3.0.0]: https://github.com/miguelandres/dotfiles-rs/compare/v2.1.0...v3.0.0
[v3.0.1]: https://github.com/miguelandres/dotfiles-rs/compare/v3.0.0...v3.0.1
[v3.0.2]: https://github.com/miguelandres/dotfiles-rs/compare/v3.0.1...v3.0.2
