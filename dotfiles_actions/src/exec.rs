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

//! This module contains the [ExecAction] that executes a command in the shell

use std::path::Path;

use dotfiles_core::action::SKIP_IN_CI_SETTING;
use dotfiles_core::error::{DotfilesError, ErrorType, execution_error};
use dotfiles_core::shell::{shell_cd_command, shell_escape};
use dotfiles_core::{Action, yaml_util};
use getset::{CopyGetters, Getters};
use log::{debug, info, trace};
use strict_yaml_rust::StrictYaml;
use subprocess::Exec;

/// Echo the command to run before running it.
pub const ECHO_SETTING: &str = "echo";
/// Command to run
pub const COMMAND_SETTING: &str = "cmd";
/// Optional description for the command to run
pub const DESCRIPTION_SETTING: &str = "description";

/// Default settings for [`ExecAction`].
#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
pub struct ExecDefaults {
  /// Prints the command before running it.
  pub echo: bool,
  /// Skips actions if running in a CI environment.
  pub skip_in_ci: bool,
}

impl ExecDefaults {
  /// Applies default overrides from a YAML hash.
  pub fn apply_yaml(&mut self, yaml: &StrictYaml) -> Result<(), DotfilesError> {
    yaml_util::process_yaml_hash_until_first_err(yaml, |key, value| match key.as_str() {
      ECHO_SETTING => {
        self.echo = yaml_util::parse_as_boolean(value)?;
        Ok(())
      }
      SKIP_IN_CI_SETTING => {
        self.skip_in_ci = yaml_util::parse_as_boolean(value)?;
        Ok(())
      }
      _ => Err(DotfilesError::from(
        format!("Action type `exec` could not parse settings, unknown setting: {key}"),
        ErrorType::InconsistentConfigurationError,
      )),
    })
  }
}

/// [ExecAction] executes a command in the shell.
#[derive(Eq, PartialEq, Debug, Getters, CopyGetters)]
pub struct ExecAction {
  /// Skips this action if it is running in a CI environment.
  skip_in_ci: bool,
  /// Command to run (prefixed with `cd "<current_dir>" && ` for direct execution)
  #[getset(get = "pub")]
  command: String,
  /// Raw command as written in configuration, without the `cd` prefix
  #[getset(get = "pub")]
  raw_command: String,
  /// Description for the command to run.
  #[getset(get = "pub")]
  description: Option<String>,
  /// Whether to print out the command for clarity.
  #[getset(get_copy = "pub")]
  echo: bool,
}

impl ExecAction {
  /// Create a new Exec Action that will run from the parent directory of the config file
  pub fn new(
    skip_in_ci: bool,
    command: String,
    description: Option<String>,
    echo: bool,
    current_dir: &Path,
  ) -> Self {
    let full_command = format!(
      "{} && {}",
      shell_cd_command(&current_dir.to_string_lossy()),
      command
    );
    let action = ExecAction {
      skip_in_ci,
      command: full_command,
      raw_command: command,
      description,
      echo,
    };
    trace!("Creating new {action:?}");
    action
  }
}

impl Action for ExecAction {
  fn execute(&self) -> Result<(), DotfilesError> {
    if let Some(description) = self.description.as_ref() {
      info!("{description}");
    }
    if self.echo {
      info!("Running command: {}", self.raw_command);
      debug!("Full shell command: {}", self.command);
    } else {
      debug!("Running command: {}", self.command);
    }
    Exec::shell(self.command()).join().map_or_else(
      |err| {
        Err(DotfilesError::from(
          format!(
            "Couldn't run command `{0}`, failed with error {1}",
            self.command(),
            err
          ),
          execution_error(Some(err), None),
        ))
      },
      |status| match status.success() {
        true => Ok(()),
        false => {
          let failure_detail = status.code().map_or_else(
            || format!("{status:?}"),
            |code| format!("error code {code}"),
          );
          Err(DotfilesError::from(
            format!("Command `{}` failed with {failure_detail}", self.command()),
            execution_error(None, Some(status)),
          ))
        }
      },
    )
  }

  fn skip_in_ci(&self) -> bool {
    self.skip_in_ci
  }

  fn generate_script(&self) -> Result<Vec<String>, DotfilesError> {
    let mut commands = Vec::new();
    if let Some(description) = self.description.as_ref() {
      commands.push(format!("printf '%s\\n' {}", shell_escape(description)));
    }
    if self.echo {
      commands.push(format!(
        "printf 'Running command: %s\\n' {}",
        shell_escape(&self.raw_command)
      ));
    }
    commands.push(format!("zsh -c {}", shell_escape(&self.raw_command)));
    Ok(commands)
  }
}

/// Static parsing function to build an ExecAction from YAML and defaults context
pub fn parse_action(
  defaults: &ExecDefaults,
  yaml: &StrictYaml,
  current_dir: &Path,
) -> Result<ExecAction, DotfilesError> {
  if let StrictYaml::String(cmd) = yaml {
    return Ok(ExecAction::new(
      defaults.skip_in_ci,
      cmd.clone(),
      None,
      defaults.echo,
      current_dir,
    ));
  }
  let cmd = yaml_util::get_string_from_yaml_hash(COMMAND_SETTING, yaml)?;
  let skip_in_ci = yaml_util::get_optional_boolean_from_yaml_hash(SKIP_IN_CI_SETTING, yaml)?
    .unwrap_or(defaults.skip_in_ci);
  let description = yaml_util::get_optional_string_from_yaml_hash(DESCRIPTION_SETTING, yaml)?;
  let echo =
    yaml_util::get_optional_boolean_from_yaml_hash(ECHO_SETTING, yaml)?.unwrap_or(defaults.echo);
  Ok(ExecAction::new(
    skip_in_ci,
    cmd,
    description,
    echo,
    current_dir,
  ))
}
