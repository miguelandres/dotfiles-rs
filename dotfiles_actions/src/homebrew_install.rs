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

#![cfg(unix)]
use dotfiles_core::action::Action;
use dotfiles_core::error::DotfilesError;
use dotfiles_core::exec_wrapper::execute_commands;
use log::info;
use std::process::Command;
use subprocess::Exec;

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
  /// Returns true if it can find a brew command
  pub fn check_brew_is_installed(&self) -> bool {
    Command::new("which")
      .arg("brew")
      .status()
      .unwrap()
      .success()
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
      #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
      {
        result?;
        info!("Configuring Homebrew shellenv in .zprofile and .bash_profile");
        execute_commands(
          vec![
            Exec::shell("echo 'eval \"$(/opt/homebrew/bin/brew shellenv)\"' >> $HOME/.zprofile"),
            Exec::shell(
              "echo 'eval \"$(/opt/homebrew/bin/brew shellenv)\"' >> $HOME/.bash_profile",
            ),
          ],
          "couldn't set .zprofile and .bash_profile to use homebrew",
          "couldn't set .zprofile and .bash_profile to use homebrew",
        )
      }
      #[cfg(target_os = "linux")]
      {
        result?;
        info!("Configuring Homebrew shellenv in .zprofile and .bash_profile");
        execute_commands(
          vec![
            Exec::shell(
              "echo 'eval \"$(/home/linuxbrew/.linuxbrew/bin/brew shellenv)\"' >> $HOME/.zprofile",
            ),
            Exec::shell(
              "echo 'eval \"$(/home/linuxbrew/.linuxbrew/bin/brew shellenv)\"' >> $HOME/.bash_profile",
            ),
          ],
          "couldn't set .zprofile and .bash_profile to use homebrew",
          "couldn't set .zprofile and .bash_profile to use homebrew",
        )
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
      "if ! command -v brew >/dev/null 2>&1; then".to_owned(),
      "  /bin/bash -c \"$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)\"".to_owned(),
    ];
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
      lines.push(
        "  echo 'eval \"$(/opt/homebrew/bin/brew shellenv)\"' >> \"$HOME/.zprofile\"".to_owned(),
      );
      lines.push(
        "  echo 'eval \"$(/opt/homebrew/bin/brew shellenv)\"' >> \"$HOME/.bash_profile\""
          .to_owned(),
      );
    }
    #[cfg(target_os = "linux")]
    {
      lines.push(
        "  echo 'eval \"$(/home/linuxbrew/.linuxbrew/bin/brew shellenv)\"' >> \"$HOME/.zprofile\""
          .to_owned(),
      );
      lines.push(
        "  echo 'eval \"$(/home/linuxbrew/.linuxbrew/bin/brew shellenv)\"' >> \"$HOME/.bash_profile\""
          .to_owned(),
      );
    }
    lines.push("fi".to_owned());
    Ok(vec![lines.join("\n")])
  }
}
