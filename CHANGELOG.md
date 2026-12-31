# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [v3.1.0] - 2026-12-31
### :sparkles: New Features
- [`142f0a4`](https://github.com/miguelandres/dotfiles-rs/commit/142f0a48d6d43b9d4ced95234b64b4d03f4f9d7a) - ensure all non-exec actions and generated scripts are idempotent *(PR [#47](https://github.com/miguelandres/dotfiles-rs/pull/47) by [@miguelandres](https://github.com/miguelandres))*
- [`4c0195c`](https://github.com/miguelandres/dotfiles-rs/commit/4c0195c7ae22cb68ac329cc1d27275fc8681499a) - gate only action execution on OS compatibility, allow cross-OS script generation *(PR [#48](https://github.com/miguelandres/dotfiles-rs/pull/48) by [@miguelandres](https://github.com/miguelandres))*
- [`8e5db7f`](https://github.com/miguelandres/dotfiles-rs/commit/8e5db7f91f1e4968829809b496b8b7cf71736464) - **core**: implement std::error::Error for DotfilesError *(PR [#50](https://github.com/miguelandres/dotfiles-rs/pull/50) by [@miguelandres](https://github.com/miguelandres))*
- [`7b9d568`](https://github.com/miguelandres/dotfiles-rs/commit/7b9d568da227cf241a7a7c97a0886806979a19bb) - log actions being performed in generated scripts *(commit by [@miguelandres](https://github.com/miguelandres))*

### :bug: Bug Fixes
- [`1b47492`](https://github.com/miguelandres/dotfiles-rs/commit/1b4749237fb27cd597cdb96eaa0d4208fa8dc0af) - **processor**: attach offending YAML node on invalid subconfig entry *(PR [#59](https://github.com/miguelandres/dotfiles-rs/pull/59) by [@miguelandres](https://github.com/miguelandres))*

### :recycle: Refactors
- [`4a892fc`](https://github.com/miguelandres/dotfiles-rs/commit/4a892fc0fc72e1d9132f72b7cf48ae753fab645d) - **actions**: remove redundant process_home_dir_in_path calls *(PR [#51](https://github.com/miguelandres/dotfiles-rs/pull/51) by [@miguelandres](https://github.com/miguelandres))*
- [`290022e`](https://github.com/miguelandres/dotfiles-rs/commit/290022e1144e84ec4852073dfa31733ba3fa36a2) - **core**: deduplicate tilde prefix escaping in shell module *(PR [#52](https://github.com/miguelandres/dotfiles-rs/pull/52) by [@miguelandres](https://github.com/miguelandres))*
- [`03ed437`](https://github.com/miguelandres/dotfiles-rs/commit/03ed437c0f5b0d02919adff30e33c6b61dfbd925) - **processor**: deduplicate display-path fallback helper *(PR [#53](https://github.com/miguelandres/dotfiles-rs/pull/53) by [@miguelandres](https://github.com/miguelandres))*
- [`14e63e2`](https://github.com/miguelandres/dotfiles-rs/commit/14e63e2bdd6481c919ca54517f549201945b90e0) - remove redundant imports and inner cfg(unix) attributes *(PR [#54](https://github.com/miguelandres/dotfiles-rs/pull/54) by [@miguelandres](https://github.com/miguelandres))*
- [`c120fdb`](https://github.com/miguelandres/dotfiles-rs/commit/c120fdb37dac3d0b21887634398db85319d90c14) - remove production unwrap() calls and enable clippy::unwrap_used *(commit by [@miguelandres](https://github.com/miguelandres))*

### :white_check_mark: Tests
- [`83a11d9`](https://github.com/miguelandres/dotfiles-rs/commit/83a11d9c9b313fa3c26649489a9807dfaca2f7d5) - fix broken, misnamed, racy, and duplicated tests *(PR [#58](https://github.com/miguelandres/dotfiles-rs/pull/58) by [@miguelandres](https://github.com/miguelandres))*
- [`f58d0cd`](https://github.com/miguelandres/dotfiles-rs/commit/f58d0cdc7cbac3801347041241e00c2be2573847) - **link**: cover force-replacing dangling and directory symlinks *(commit by [@miguelandres](https://github.com/miguelandres))*

### :wrench: Chores
- [`a3aad59`](https://github.com/miguelandres/dotfiles-rs/commit/a3aad59b1e4a7c61cada08e00d0652f6fba2d468) - **ci**: run pull_request workflows on all target branches *(PR [#57](https://github.com/miguelandres/dotfiles-rs/pull/57) by [@miguelandres](https://github.com/miguelandres))*
- [`b2b14f9`](https://github.com/miguelandres/dotfiles-rs/commit/b2b14f99a265ad1f15fe38d18301767aea4c1d93) - bump version to 3.1.0, centralize deps, and clean up config *(commit by [@miguelandres](https://github.com/miguelandres))*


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
[v3.1.0]: https://github.com/miguelandres/dotfiles-rs/compare/v3.0.2...v3.1.0
