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

//! This module contains the [HomebrewInstallAction] that installs
//! homebrew on a macOS computer

use dotfiles_core::action::Action;
use dotfiles_core::error::DotfilesError;
use dotfiles_core::exec_wrapper::execute_commands;
#[cfg(any(target_os = "linux", all(target_os = "macos", target_arch = "aarch64")))]
use dotfiles_core::path::process_home_dir_in_path;
#[cfg(any(target_os = "linux", all(target_os = "macos", target_arch = "aarch64")))]
use log::debug;
use log::info;
use std::fs;
#[cfg(any(target_os = "linux", all(target_os = "macos", target_arch = "aarch64")))]
use std::fs::OpenOptions;
#[cfg(any(target_os = "linux", all(target_os = "macos", target_arch = "aarch64")))]
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};
use subprocess::Exec;

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
const DEFAULT_BREW_BIN: &str = "/opt/homebrew/bin/brew";
#[cfg(all(target_os = "macos", not(target_arch = "aarch64")))]
const DEFAULT_BREW_BIN: &str = "/usr/local/bin/brew";
#[cfg(target_os = "linux")]
const DEFAULT_BREW_BIN: &str = "/home/linuxbrew/.linuxbrew/bin/brew";

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
const BREW_SHELLENV_LINE: &str = "eval \"$(/opt/homebrew/bin/brew shellenv)\"";
#[cfg(target_os = "linux")]
const BREW_SHELLENV_LINE: &str = "eval \"$(/home/linuxbrew/.linuxbrew/bin/brew shellenv)\"";

fn is_executable(path: &Path) -> bool {
  fs::metadata(path).is_ok_and(|meta| meta.is_file() && (meta.permissions().mode() & 0o111 != 0))
}

#[cfg(any(target_os = "linux", all(target_os = "macos", target_arch = "aarch64")))]
fn ensure_line_in_file(path: &Path, line: &str) -> Result<(), DotfilesError> {
  let existing = match fs::read_to_string(path) {
    Ok(contents) => Some(contents),
    Err(err) if err.kind() == io::ErrorKind::NotFound => None,
    Err(err) => return Err(DotfilesError::from_io_error(err)),
  };
  if let Some(ref contents) = existing
    && contents.lines().any(|existing_line| existing_line == line)
  {
    debug!(
      "{} already contains Homebrew shellenv, skipping",
      path.display()
    );
    return Ok(());
  }
  let mut file = OpenOptions::new()
    .create(true)
    .append(true)
    .open(path)
    .map_err(DotfilesError::from_io_error)?;
  if let Some(contents) = existing
    && !contents.is_empty()
    && !contents.ends_with('\n')
  {
    file
      .write_all(b"\n")
      .map_err(DotfilesError::from_io_error)?;
  }
  writeln!(file, "{line}").map_err(DotfilesError::from_io_error)
}

/// [HomebrewInstallAction] installs homebrew.
pub struct HomebrewInstallAction {}

impl Default for HomebrewInstallAction {
  fn default() -> Self {
    Self::new()
  }
}

impl HomebrewInstallAction {
  /// Constructs a new [HomebrewInstallAction]
  pub fn new() -> Self {
    HomebrewInstallAction {}
  }
  /// Returns true if `brew` is available on `PATH` or installed at the platform's default prefix.
  pub fn check_brew_is_installed(&self) -> bool {
    Command::new("which")
      .arg("brew")
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .status()
      .is_ok_and(|status| status.success())
      || is_executable(Path::new(DEFAULT_BREW_BIN))
  }
}

impl Action for HomebrewInstallAction {
  fn execute(&self) -> Result<(), DotfilesError> {
    if !self.check_brew_is_installed() {
      info!("Running Homebrew installation script");
      let result = execute_commands(
        vec![Exec::shell(
          "/bin/bash -c \"$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)\"",
        )],
        "Error running homebrew installer",
        "Couldn't run homebrew installer",
      );
      #[cfg(not(any(target_os = "linux", all(target_os = "macos", target_arch = "aarch64"))))]
      return result;
      #[cfg(any(target_os = "linux", all(target_os = "macos", target_arch = "aarch64")))]
      {
        result?;
        info!("Configuring Homebrew shellenv in .zprofile and .bash_profile");
        ensure_line_in_file(
          &process_home_dir_in_path(Path::new("~/.zprofile")),
          BREW_SHELLENV_LINE,
        )?;
        ensure_line_in_file(
          &process_home_dir_in_path(Path::new("~/.bash_profile")),
          BREW_SHELLENV_LINE,
        )?;
        Ok(())
      }
    } else {
      info!("Homebrew is already installed, skipping");
      Ok(())
    }
  }

  fn skip_in_ci(&self) -> bool {
    false
  }

  fn generate_script(&self) -> Result<Vec<String>, DotfilesError> {
    let mut lines = vec![
      format!("if ! command -v brew >/dev/null 2>&1 && [ ! -x {DEFAULT_BREW_BIN} ]; then"),
      "  printf '%s\\n' 'Installing Homebrew'".to_owned(),
      "  /bin/bash -c \"$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)\"".to_owned(),
    ];
    #[cfg(any(target_os = "linux", all(target_os = "macos", target_arch = "aarch64")))]
    {
      lines.push(format!(
        "  grep -qxF '{BREW_SHELLENV_LINE}' \"$HOME/.zprofile\" 2>/dev/null || echo '{BREW_SHELLENV_LINE}' >> \"$HOME/.zprofile\""
      ));
      lines.push(format!(
        "  grep -qxF '{BREW_SHELLENV_LINE}' \"$HOME/.bash_profile\" 2>/dev/null || echo '{BREW_SHELLENV_LINE}' >> \"$HOME/.bash_profile\""
      ));
    }
    lines.push("fi".to_owned());
    Ok(vec![lines.join("\n")])
  }
}

#[cfg(test)]
mod tests {
  use super::{DEFAULT_BREW_BIN, HomebrewInstallAction};
  use dotfiles_core::action::Action;
  use std::process::Command;

  #[test]
  fn generate_script_checks_path_and_default_binary_and_guards_profile_appends() {
    let action = HomebrewInstallAction::new();
    let script = action.generate_script().unwrap();
    assert_eq!(script.len(), 1);
    assert!(script[0].starts_with(&format!(
      "if ! command -v brew >/dev/null 2>&1 && [ ! -x {DEFAULT_BREW_BIN} ]; then\n"
    )));
    assert!(script[0].contains("Installing Homebrew"));
    #[cfg(any(target_os = "linux", all(target_os = "macos", target_arch = "aarch64")))]
    {
      assert!(script[0].contains("grep -qxF"));
      assert!(script[0].contains("$HOME/.zprofile"));
      assert!(script[0].contains("$HOME/.bash_profile"));
    }

    // Verify valid zsh syntax
    let syntax = Command::new("zsh")
      .arg("-n")
      .arg("-c")
      .arg(format!("#!/bin/zsh\nset -eu\n{}\n", script[0]))
      .output()
      .unwrap();
    assert!(
      syntax.status.success(),
      "zsh -n failed: {}",
      String::from_utf8_lossy(&syntax.stderr)
    );
  }

  #[cfg(any(target_os = "linux", all(target_os = "macos", target_arch = "aarch64")))]
  #[test]
  fn ensure_line_in_file_is_idempotent() {
    use super::{BREW_SHELLENV_LINE, ensure_line_in_file};
    use std::env;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .unwrap()
      .as_nanos();
    let tmp = env::temp_dir().join(format!(
      "dotfiles_brew_profile_{}_{}",
      std::process::id(),
      nanos
    ));
    fs::create_dir_all(&tmp).unwrap();

    // Creating a new profile file and calling twice adds the line only once
    let new_profile = tmp.join(".zprofile");
    ensure_line_in_file(&new_profile, BREW_SHELLENV_LINE).unwrap();
    ensure_line_in_file(&new_profile, BREW_SHELLENV_LINE).unwrap();
    assert_eq!(
      fs::read_to_string(&new_profile).unwrap(),
      format!("{BREW_SHELLENV_LINE}\n")
    );

    // Existing file without trailing newline gets a clean newline separator and no duplicate
    let existing_profile = tmp.join(".bash_profile");
    fs::write(&existing_profile, "export FOO=bar").unwrap();
    ensure_line_in_file(&existing_profile, BREW_SHELLENV_LINE).unwrap();
    ensure_line_in_file(&existing_profile, BREW_SHELLENV_LINE).unwrap();
    assert_eq!(
      fs::read_to_string(&existing_profile).unwrap(),
      format!("export FOO=bar\n{BREW_SHELLENV_LINE}\n")
    );

    fs::remove_dir_all(&tmp).unwrap();
  }
}
