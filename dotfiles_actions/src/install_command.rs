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

//! Common representation for package-manager commands (e.g. `brew`, `apt`, `mas`).

use dotfiles_core::{error::DotfilesError, exec_wrapper::execute_commands, shell::shell_escape};
use getset::{CopyGetters, Getters};
use log::{debug, info};
use subprocess::Exec;

/// Represents a package-manager command (such as `brew install`, `apt install`, or `mas install`)
/// that can be executed directly or formatted as a shell command.
#[derive(Eq, PartialEq, Debug, Clone, Getters, CopyGetters)]
pub struct InstallCommand {
  /// The program name (e.g. `"brew"`, `"sudo"`, `"mas"`).
  #[getset(get_copy = "pub")]
  program: &'static str,
  /// The arguments passed to the command.
  #[getset(get = "pub")]
  args: Vec<String>,
  /// The short action name used in error messages (e.g. `"apt install"`, `"mas"`).
  #[getset(get_copy = "pub")]
  action_name: &'static str,
  /// The human-readable description used in logs and error messages.
  #[getset(get_copy = "pub")]
  action_description: &'static str,
  /// Formatted labels of the items being installed.
  #[getset(get = "pub")]
  items: Vec<String>,
}

impl InstallCommand {
  /// Constructs a new [`InstallCommand`].
  pub fn new(
    program: &'static str,
    args: Vec<String>,
    action_name: &'static str,
    action_description: &'static str,
    items: Vec<String>,
  ) -> Self {
    Self {
      program,
      args,
      action_name,
      action_description,
      items,
    }
  }

  /// Formats this command as a shell command string.
  pub fn to_shell_command(&self) -> String {
    let mut parts = Vec::with_capacity(1 + self.args.len());
    parts.push(shell_escape(self.program));
    for arg in &self.args {
      parts.push(shell_escape(arg));
    }
    parts.join(" ")
  }

  /// Executes this command.
  pub fn execute(&self) -> Result<(), DotfilesError> {
    let item_list = self.items.join(", ");
    let mut chars = self.action_description.chars();
    let capitalized_description = match chars.next() {
      Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
      None => String::new(),
    };
    info!("{capitalized_description}: {item_list}");
    debug!("Running command: {}", self.to_shell_command());
    let mut cmd = Exec::cmd(self.program);
    for arg in &self.args {
      cmd = cmd.arg(arg);
    }
    execute_commands(
      vec![cmd],
      &format!("Couldn't {} {}", self.action_name, item_list),
      &format!(
        "Unexpected error while {} {}",
        self.action_description, item_list
      ),
    )
  }
}
