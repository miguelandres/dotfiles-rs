# dotfiles-rs

[![Build Status](https://github.com/miguelandres/dotfiles-rs/actions/workflows/rust_build_and_test.yml/badge.svg?branch=main)](https://github.com/miguelandres/dotfiles-rs/actions/workflows/rust_build_and_test.yml)
[![Rust Documentation](https://github.com/miguelandres/dotfiles-rs/actions/workflows/rust_doc_generator.yml/badge.svg?branch=main)](https://miguelandres.github.io/dotfiles-rs/dotfiles_core/index.html)

Rust Documentation: [`dotfiles_core`][doc-core] |
[`dotfiles_actions`][doc-actions] | [`dotfiles_processor`][doc-processor]

[doc-core]: https://miguelandres.github.io/dotfiles-rs/dotfiles_core/index.html
[doc-actions]: https://miguelandres.github.io/dotfiles-rs/dotfiles_actions/index.html
[doc-processor]: https://miguelandres.github.io/dotfiles-rs/dotfiles_processor/index.html

Dotfiles-rs is an automation framework that can be used for dotfiles
configuration. It was inspired by
[`anishathalye/dotbot`](https://github.com/anishathalye/dotbot) and rewritten in
rust in part to improve maintainability and in part for curiosity about the Rust
language.

## Core Concepts

A `dotfiles-rs` configuration is, in practice, a list of steps (actions) that
execute linearly. This configuration is expressed across one or multiple files,
to allow for modularization and reuse of these configurations.

### Actions & Action Types

An action is a task that `dotfiles-rs` can execute. Currently the following
action types are supported:

* [`apt`](docs/apt.md): uses apt to install packages
* [`brew`](docs/brew.md): uses homebrew to install formulae, casks or Mac App
  Store apps via `mas`
* [`create`](docs/create.md): creates a new directory
* [`exec`](docs/exec.md): runs a command in zsh
* [`link`](docs/link.md): creates a symlink to a file or directory
* [`subconfig`](docs/subconfig.md): calls into another configuration file, this
  allows modularization

Actions are specified in the `steps` object in a YAML configuration file to
define the steps that `dotfiles-rs` executes.

```yaml
steps:
 - create:
  - ~/src
 - exec:
   - 'cd ~/src && git clone https://github.com/miguelandres/dotfiles_v2'
 - create:
  - dir: ~/.oh-my-zsh/custom
    create_parent_dirs: true
 - link:
  - ~/.oh-my-zsh/custom/something: ~/src/dotfiles_v2/something
  - ~/.oh-my-zsh/custom/something_else: something_else_in_this_dir
```

Notice that in the example above:

* Action types can be invoked more than once to generate the actions in the right
  order
* Some action types (create, link, exec) have short-hand versions and versions
  where more settings can be specified
* Actions support both absolute paths (or relative to the home dir, `~`) and
  paths relative to the configuration file

**Hint**: All actions have a `skip_in_ci` setting, which defaults to false,
if you set it to true the step will be skipped
if `dotfiles-rs` determines that it's being run in a known CI environment.

### Defaults

Defaults are settings for each action type that can be shared across multiple
actions of the same type in the same file or context.

For example, if you always (or almost always) use the same setting for a
specific action type, you can set it up in a `defaults` section and then only
specify it in cases where you need to override that default.

That means that the following file ...

```yaml
steps:
 - create:
  - ~/src
  - dir: ~/.vim/plugins
    create_parent_dirs: true
  - dir: ~/.oh-my-zsh/custom
    create_parent_dirs: true
```

... would be equivalent to ...

```yaml
defaults:
  create:
   create_parent_dirs: true

steps:
 - create:
  - dir: ~/src
    create_parent_dirs: false
  - ~/.vim/plugins
  - ~/.oh-my-zsh/custom
```

### Configurations and contexts

* Each file is a
  [`Context`](https://miguelandres.github.io/dotfiles-rs/dotfiles_processor/context/struct.Context.html).
  A context contains defaults for the entire context, and subcontexts
* A subcontext is created by invoking a file from another using the `subconfig`
  action. Defaults are inherited from the parent context (file) and can be
  overridden at any level if necessary
* All paths in a file are relative to the directory where the file is located,
  though all symlinks will resolve the absolute path and point to the absolute
  path
* `exec` actions run with the current directory set to the directory that
  contains the configuration file

## CLI Usage

### Subcommands

* `dotfiles apply-config <FILE> [-n|--dry-run]`: applies the configuration in
  `<FILE>`. Pass `-n` / `--dry-run` to validate the configuration without
  executing actions.
* `dotfiles generate-script <FILE> [-o|--output <PATH>]`: generates a portable
  `zsh` script equivalent to applying `<FILE>`. Prints to stdout if `-o` is
  omitted, or writes an executable script to `<PATH>`.
* `dotfiles install-homebrew`: installs Homebrew on macOS or Linux.
* `dotfiles install-oh-my-zsh [--skip-chsh]`: installs Oh My Zsh and sets
  `zsh` as the default shell unless `--skip-chsh` is passed.

### Logging Flags

All subcommands accept the following mutually exclusive global logging flags
(defaulting to `info`):

* `-v`, `--verbose`: increases verbosity (`-v` for `debug`, `-vv` for `trace`).
* `-q`, `--quiet`: suppresses informational and warning logs (errors only).
* `-l`, `--log-level`, `--log-level-filter <LEVEL>`: sets the log level
  explicitly (`off`, `error`, `warn`, `info`, `debug`, `trace`).
