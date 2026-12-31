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

//! This module contains the [OhMyZshInstallAction] that sets up ohmyzsh

use dotfiles_core::action::Action;
use dotfiles_core::error::DotfilesError;
use dotfiles_core::exec_wrapper::execute_commands;
use dotfiles_core::path::{find_executable_in_path, process_home_dir_in_path};
use getset::CopyGetters;
use log::{debug, info};
use std::path::Path;
use std::process::Command;

/// [OhMyZshInstallAction] sets up ohmyzsh.
#[derive(CopyGetters)]
pub struct OhMyZshInstallAction {
  /// Skips running `chsh` to set `zsh` as the default shell.
  #[getset(get_copy = "pub")]
  skip_chsh: bool,
}

impl OhMyZshInstallAction {
  /// Constructs a new [OhMyZshInstallAction]
  pub fn new(skip_chsh: bool) -> Self {
    OhMyZshInstallAction { skip_chsh }
  }
  /// Returns true if it can find a zsh executable on `PATH`.
  pub fn check_zsh_is_installed(&self) -> bool {
    find_executable_in_path("zsh").is_some()
  }
  /// Returns true if `$SHELL` already points to the resolved `zsh` executable.
  fn is_zsh_default_shell(&self) -> bool {
    let Ok(current_shell) = std::env::var("SHELL") else {
      return false;
    };
    find_executable_in_path("zsh").is_some_and(|zsh_path| Path::new(&current_shell) == zsh_path)
  }
  /// Returns true if the `$ZSH` environment var is non-empty or `~/.oh-my-zsh` exists
  pub fn check_oh_my_zsh_is_installed(&self) -> bool {
    std::env::var("ZSH").is_ok_and(|val| !val.is_empty())
      || process_home_dir_in_path(Path::new("~/.oh-my-zsh")).is_dir()
  }
}

impl Action for OhMyZshInstallAction {
  fn name(&self) -> &'static str {
    "install-oh-my-zsh"
  }

  fn execute(&self) -> Result<(), DotfilesError> {
    if self.check_oh_my_zsh_is_installed() {
      info!("Oh My Zsh is already installed, skipping");
      return Ok(());
    }
    if !self.check_zsh_is_installed() {
      info!("zsh is not installed, installing zsh");
      #[cfg(target_os = "linux")]
      let cmd = {
        let mut cmd = Command::new("sudo");
        cmd.args(["apt", "install", "-y", "zsh"]);
        cmd
      };
      #[cfg(target_os = "macos")]
      let cmd = {
        let mut cmd = Command::new("brew");
        cmd.args(["install", "zsh"]);
        cmd
      };
      execute_commands(
        vec![cmd],
        "Couldn't run zsh installation",
        "Unexpected error while running zsh installation",
      )?;
    }

    if self.skip_chsh {
      debug!("Skipping chsh (--skip-chsh enabled)");
    } else if self.is_zsh_default_shell() {
      debug!("Default shell is already zsh, skipping chsh");
    } else {
      info!("Setting zsh as default shell with chsh");
      let mut cmd = Command::new("sh");
      cmd.args(["-c", "chsh -s \"$(command -v zsh)\""]);
      execute_commands(
        vec![cmd],
        "Couldn't run chsh to set the shell to zsh",
        "Unexpected error while running chsh to set the shell to zsh",
      )?;
    }
    info!("Running Oh My Zsh installation script");
    let mut cmd = Command::new("sh");
    cmd.args([
      "-c",
      "sh -c \"$(curl -fsSL https://raw.github.com/ohmyzsh/ohmyzsh/master/tools/install.sh)\"",
    ]);
    execute_commands(
      vec![cmd],
      "Couldn't install ohmyzsh",
      "Unexpected error while installing ohmyzsh",
    )
  }

  fn skip_in_ci(&self) -> bool {
    false
  }

  fn generate_script(&self) -> Result<Vec<String>, DotfilesError> {
    let mut lines = vec![
      "if [ -z \"${ZSH:-}\" ] && [ ! -d \"$HOME/.oh-my-zsh\" ]; then".to_owned(),
      "  if ! command -v zsh >/dev/null 2>&1; then".to_owned(),
      "    printf '%s\\n' 'Installing zsh'".to_owned(),
      "    case \"$(uname -s)\" in".to_owned(),
      "      Linux) sudo apt install -y zsh ;;".to_owned(),
      "      Darwin) brew install zsh ;;".to_owned(),
      "      *) printf 'Unsupported OS for installing zsh: %s\\n' \"$(uname -s)\" >&2; exit 1 ;;"
        .to_owned(),
      "    esac".to_owned(),
      "  fi".to_owned(),
    ];
    if !self.skip_chsh {
      lines.push("  if [ \"${SHELL:-}\" != \"$(command -v zsh)\" ]; then".to_owned());
      lines.push("    printf '%s\\n' 'Setting zsh as default shell'".to_owned());
      lines.push("    chsh -s \"$(command -v zsh)\"".to_owned());
      lines.push("  fi".to_owned());
    }
    lines.push("  printf '%s\\n' 'Installing Oh My Zsh'".to_owned());
    lines.push(
      "  sh -c \"$(curl -fsSL https://raw.github.com/ohmyzsh/ohmyzsh/master/tools/install.sh)\""
        .to_owned(),
    );
    lines.push("fi".to_owned());
    Ok(vec![lines.join("\n")])
  }
}

#[cfg(test)]
mod tests {
  use super::OhMyZshInstallAction;
  use dotfiles_core::action::Action;
  use std::env;
  use std::fs;
  use std::path::PathBuf;
  use std::sync::Mutex;
  use std::time::{SystemTime, UNIX_EPOCH};

  static ENV_LOCK: Mutex<()> = Mutex::new(());

  struct EnvGuard {
    prev_home: Option<String>,
    prev_zsh: Option<String>,
    temp_dir: PathBuf,
  }

  impl EnvGuard {
    fn new(prefix: &str) -> Self {
      let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
      let temp_dir = env::temp_dir().join(format!("{}_{}_{}", prefix, std::process::id(), nanos));
      fs::create_dir_all(&temp_dir).unwrap();
      let prev_home = env::var("HOME").ok();
      let prev_zsh = env::var("ZSH").ok();
      // SAFETY: Synchronized by ENV_LOCK across tests in this module.
      unsafe {
        env::set_var("HOME", &temp_dir);
        env::remove_var("ZSH");
      }
      Self {
        prev_home,
        prev_zsh,
        temp_dir,
      }
    }
  }

  impl Drop for EnvGuard {
    fn drop(&mut self) {
      // SAFETY: Synchronized by ENV_LOCK across tests in this module.
      unsafe {
        match &self.prev_home {
          Some(val) => env::set_var("HOME", val),
          None => env::remove_var("HOME"),
        }
        match &self.prev_zsh {
          Some(val) => env::set_var("ZSH", val),
          None => env::remove_var("ZSH"),
        }
      }
      let _ = fs::remove_dir_all(&self.temp_dir);
    }
  }

  #[test]
  fn detects_oh_my_zsh_via_env_or_home_directory() {
    let _lock = ENV_LOCK.lock().unwrap();
    let guard = EnvGuard::new("dotfiles_omz_check");
    let action = OhMyZshInstallAction::new(true);

    assert!(!action.check_oh_my_zsh_is_installed());

    // SAFETY: Synchronized by ENV_LOCK.
    unsafe {
      env::set_var("ZSH", "");
    }
    assert!(!action.check_oh_my_zsh_is_installed());

    // SAFETY: Synchronized by ENV_LOCK.
    unsafe {
      env::set_var("ZSH", "/custom/oh-my-zsh");
    }
    assert!(action.check_oh_my_zsh_is_installed());

    // SAFETY: Synchronized by ENV_LOCK.
    unsafe {
      env::remove_var("ZSH");
    }
    assert!(!action.check_oh_my_zsh_is_installed());

    fs::create_dir_all(guard.temp_dir.join(".oh-my-zsh")).unwrap();
    assert!(action.check_oh_my_zsh_is_installed());
  }

  #[test]
  fn generate_script_checks_env_and_default_dir() {
    let action = OhMyZshInstallAction::new(true);
    let script = action.generate_script().unwrap();
    assert_eq!(script.len(), 1);
    assert!(
      script[0].starts_with("if [ -z \"${ZSH:-}\" ] && [ ! -d \"$HOME/.oh-my-zsh\" ]; then\n")
    );
    assert!(script[0].contains("case \"$(uname -s)\" in"));
    assert!(script[0].contains("Linux) sudo apt install -y zsh ;;"));
    assert!(script[0].contains("Darwin) brew install zsh ;;"));
    assert!(!script[0].contains("chsh"));

    let with_chsh = OhMyZshInstallAction::new(false);
    let chsh_script = with_chsh.generate_script().unwrap();
    assert_eq!(chsh_script.len(), 1);
    assert!(chsh_script[0].contains(
      "if [ \"${SHELL:-}\" != \"$(command -v zsh)\" ]; then\n    printf '%s\\n' 'Setting zsh as default shell'\n    chsh -s \"$(command -v zsh)\"\n  fi"
    ));

    // Running generated script when ~/.oh-my-zsh already exists is a no-op in zsh
    let _lock = ENV_LOCK.lock().unwrap();
    let guard = EnvGuard::new("dotfiles_omz_script_idem");
    fs::create_dir_all(guard.temp_dir.join(".oh-my-zsh")).unwrap();
    let out = std::process::Command::new("zsh")
      .arg("-c")
      .arg(format!("#!/bin/zsh\nset -eu\n{}\n", chsh_script[0]))
      .env("HOME", &guard.temp_dir)
      .env_remove("ZSH")
      .output()
      .unwrap();
    assert!(
      out.status.success(),
      "omz script failed when already installed: {}",
      String::from_utf8_lossy(&out.stderr)
    );
  }
}
