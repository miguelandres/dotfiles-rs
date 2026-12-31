// Copyright (c) 2021-2026 Miguel Barreto and others
//
// Permission is hereby granted, free of charge, to any person obtaining
// a copy of this software and associated documentation files (the
// "Software"), to deal in the Software without restriction, including
// without limitation the rights to use, copy, modify, merge, publish,
// distribute, sublicense, and/or sell copies of the Software, and to
// permit persons to whom the Software is furnished to do so, subject to
// the following conditions:
//
// The above copyright notice and this permission notice shall be
// included in all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
// EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
// MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
// NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
// LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
// OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
// WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

//! Command-line flag definitions and logging verbosity options.

use clap::{ArgAction, Parser, Subcommand, ValueEnum};
use log::LevelFilter;

/// Parsed top-level command-line arguments for `dotfiles`.
#[derive(Parser)]
#[command(author, version)]
#[command(name = "dotfiles")]
#[command(bin_name = "dotfiles")]
#[command(
  about = "A simple dotfile manager that can be configured using yaml. See https://github.com/miguelandres/dotfiles-rs"
)]
pub struct FlagData {
  /// Subcommand to run.
  #[command(subcommand)]
  pub command: Command,
  /// Sets the logging verbosity level explicitly (default: info).
  #[arg(
    value_enum,
    short = 'l',
    long,
    alias = "log-level",
    global = true,
    conflicts_with_all = ["verbose", "quiet"]
  )]
  pub log_level_filter: Option<LogLevelFilter>,
  /// Increases log verbosity (-v for debug, -vv for trace).
  #[arg(
    short = 'v',
    long = "verbose",
    action = ArgAction::Count,
    global = true,
    conflicts_with_all = ["log_level_filter", "quiet"]
  )]
  pub verbose: u8,
  /// Suppresses informational and warning logs, showing only errors.
  #[arg(
    short = 'q',
    long = "quiet",
    global = true,
    conflicts_with_all = ["log_level_filter", "verbose"]
  )]
  pub quiet: bool,
}

impl FlagData {
  /// Returns the effective log level derived from `--log-level-filter`, `-v`/`--verbose`, and
  /// `-q`/`--quiet` (defaulting to [`LogLevelFilter::Info`]).
  pub fn effective_log_level(&self) -> LogLevelFilter {
    if let Some(level) = self.log_level_filter {
      return level;
    }
    if self.quiet {
      return LogLevelFilter::Error;
    }
    match self.verbose {
      0 => LogLevelFilter::Info,
      1 => LogLevelFilter::Debug,
      _ => LogLevelFilter::Trace,
    }
  }
}

/// Logging verbosity levels accepted on the command line.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum LogLevelFilter {
  /// A level lower than all log levels.
  Off,
  /// Corresponds to the `Error` log level.
  Error,
  /// Corresponds to the `Warn` log level.
  Warn,
  /// Corresponds to the `Info` log level.
  Info,
  /// Corresponds to the `Debug` log level.
  Debug,
  /// Corresponds to the `Trace` log level.
  Trace,
}

impl LogLevelFilter {
  /// Returns the lowercase CLI argument string corresponding to this log level.
  pub fn as_cli_str(self) -> &'static str {
    match self {
      LogLevelFilter::Off => "off",
      LogLevelFilter::Error => "error",
      LogLevelFilter::Warn => "warn",
      LogLevelFilter::Info => "info",
      LogLevelFilter::Debug => "debug",
      LogLevelFilter::Trace => "trace",
    }
  }
}

impl From<LogLevelFilter> for LevelFilter {
  fn from(level: LogLevelFilter) -> Self {
    match level {
      LogLevelFilter::Off => LevelFilter::Off,
      LogLevelFilter::Error => LevelFilter::Error,
      LogLevelFilter::Warn => LevelFilter::Warn,
      LogLevelFilter::Info => LevelFilter::Info,
      LogLevelFilter::Debug => LevelFilter::Debug,
      LogLevelFilter::Trace => LevelFilter::Trace,
    }
  }
}

/// Top-level subcommands supported by the `dotfiles` CLI.
#[derive(Subcommand)]
pub enum Command {
  /// Installs Homebrew on Mac or Linuxbrew on Linux, see <http://brew.sh>
  #[cfg(any(target_os = "linux", target_os = "macos"))]
  InstallHomebrew,
  /// Installs Oh My Zsh! and sets `zsh` as the shell, see <https://ohmyz.sh/>
  #[cfg(unix)]
  InstallOhMyZsh {
    /// Skips running `chsh` to set `zsh` as the shell
    #[arg(long = "skip-chsh", default_value_t = false)]
    skip_chsh: bool,
  },
  /// Applies the configuration in the file passed as argument.
  #[command(arg_required_else_help = true)]
  ApplyConfig {
    /// Configuration file that describes what to do.
    file: String,
    /// Only parse the configuration, do not run it.
    #[arg(short = 'n', long = "dry-run", default_value_t = false)]
    dry_run: bool,
  },
  /// Generates a zsh script with all commands required to apply the configuration.
  #[command(arg_required_else_help = true)]
  GenerateScript {
    /// Configuration file that describes what to do.
    file: String,
    /// Optional output file path. Prints to stdout if omitted.
    #[arg(short = 'o', long = "output")]
    output: Option<String>,
  },
}
