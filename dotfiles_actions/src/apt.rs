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

//! This module contains the [AptAction] that installs
//! packages using apt on debian-based distros

#![cfg(unix)]
use crate::install_command::InstallCommand;
use dotfiles_core::error::{DotfilesError, ErrorType};
use dotfiles_core::yaml_util;
use dotfiles_core::{Action, action::SKIP_IN_CI_SETTING};
use getset::Getters;
use log::{debug, trace};
use std::path::Path;
use strict_yaml_rust::StrictYaml;

fn apt_install_command(items: &[String]) -> InstallCommand {
  let mut args = vec!["apt".into(), "install".into(), "-y".into()];
  args.extend(items.iter().cloned());
  InstallCommand::new(
    "sudo",
    args,
    "apt install",
    "installing apt packages",
    items.to_vec(),
  )
}

/// The string that identifies the list of packages to install
pub const PACKAGE_SETTING: &str = "package";

/// Default settings for [`AptAction`].
#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
pub struct AptDefaults {
  /// Skips actions if running in a CI environment.
  pub skip_in_ci: bool,
}

impl AptDefaults {
  /// Applies default overrides from a YAML hash.
  pub fn apply_yaml(&mut self, yaml: &StrictYaml) -> Result<(), DotfilesError> {
    yaml_util::process_yaml_hash_until_first_err(yaml, |key, value| match key.as_str() {
      SKIP_IN_CI_SETTING => {
        self.skip_in_ci = yaml_util::parse_as_boolean(value)?;
        Ok(())
      }
      _ => Err(DotfilesError::from(
        format!("Action type `apt` could not parse settings, unknown setting: {key}"),
        ErrorType::InconsistentConfigurationError,
      )),
    })
  }
}

/// [AptAction] Installs software using apt.
#[derive(Eq, PartialEq, Debug, Getters)]
pub struct AptAction {
  /// Skips this action if it is running in a CI environment.
  skip_in_ci: bool,
  /// List of packages to install.
  #[getset(get = "pub")]
  packages: Vec<String>,
}

impl AptAction {
  /// Constructs a new [AptAction]
  pub fn new(skip_in_ci: bool, packages: Vec<String>) -> Self {
    let action = AptAction {
      skip_in_ci,
      packages,
    };
    trace!("Creating new {action:?}");
    action
  }
}

impl Action for AptAction {
  fn execute(&self) -> Result<(), DotfilesError> {
    if self.packages.is_empty() {
      debug!("No apt packages specified, skipping");
    } else {
      apt_install_command(&self.packages).execute()?;
    }
    Ok(())
  }

  fn skip_in_ci(&self) -> bool {
    self.skip_in_ci
  }

  fn generate_script(&self) -> Result<Vec<String>, DotfilesError> {
    if !self.packages.is_empty() {
      Ok(vec![apt_install_command(&self.packages).to_shell_command()])
    } else {
      Ok(vec![])
    }
  }
}

/// Static parsing function to build a list of AptActions from YAML and defaults context
pub fn parse_action_list(
  defaults: &AptDefaults,
  yaml: &StrictYaml,
  _current_dir: &Path,
) -> Result<Vec<AptAction>, DotfilesError> {
  let skip_in_ci = yaml_util::get_optional_boolean_from_yaml_hash(SKIP_IN_CI_SETTING, yaml)?
    .unwrap_or(defaults.skip_in_ci);
  let packages = yaml_util::get_optional_string_array_from_yaml_hash(PACKAGE_SETTING, yaml)?;
  Ok(vec![AptAction::new(skip_in_ci, packages)])
}
