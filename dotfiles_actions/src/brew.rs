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

//! This module contains the [BrewAction] that installs
//! a brew formula using homebrew

#![cfg(unix)]
use crate::install_command::InstallCommand;
use dotfiles_core::error::{DotfilesError, ErrorType};
#[cfg(target_os = "macos")]
use dotfiles_core::yaml_util::{fold_hash_until_first_err, process_value_from_yaml_hash};
use dotfiles_core::yaml_util::{
  get_optional_boolean_from_yaml_hash, get_optional_string_array_from_yaml_hash, parse_as_boolean,
  process_yaml_hash_until_first_err,
};
use dotfiles_core::{Action, action::SKIP_IN_CI_SETTING};
use getset::{CopyGetters, Getters};
use log::trace;
#[cfg(target_os = "macos")]
use std::fmt::Display;
use std::path::Path;
use strict_yaml_rust::StrictYaml;
#[cfg(target_os = "macos")]
#[derive(Getters, CopyGetters, Eq, PartialEq, Debug, Clone)]
/// An item to download from the app store
pub struct MacAppStoreItem {
  #[getset(get_copy = "pub")]
  /// Numeric ID from the app store
  id: i64,
  #[getset(get = "pub")]
  /// Human readable name.
  name: String,
}

#[cfg(target_os = "macos")]
impl From<(i64, String)> for MacAppStoreItem {
  fn from(value: (i64, String)) -> Self {
    MacAppStoreItem {
      id: value.0,
      name: value.1,
    }
  }
}

#[cfg(target_os = "macos")]
impl Display for MacAppStoreItem {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "id: {}, name: {}", self.id, self.name)
  }
}

/// Builds the `mas install` [`InstallCommand`] for the given Mac App Store items.
#[cfg(target_os = "macos")]
pub fn mas_install_command(items: &[MacAppStoreItem]) -> InstallCommand {
  let mut args = vec!["install".into()];
  args.extend(items.iter().map(|it| it.id().to_string()));
  let labels = items.iter().map(ToString::to_string).collect();
  InstallCommand::new("mas", args, "mas", "installing from Mac App Store", labels)
}

fn brew_tap_command(tap: &str) -> InstallCommand {
  InstallCommand::new(
    "brew",
    vec!["tap".into(), tap.into()],
    "tap",
    "tapping",
    vec![tap.into()],
  )
}

fn brew_trust_command(tap: &str) -> InstallCommand {
  InstallCommand::new(
    "brew",
    vec!["trust".into(), tap.into()],
    "trust",
    "trusting",
    vec![tap.into()],
  )
}

fn brew_install_formulae_command(items: &[String]) -> InstallCommand {
  let mut args = vec!["install".into()];
  args.extend(items.iter().cloned());
  InstallCommand::new(
    "brew",
    args,
    "install formula",
    "installing Homebrew formulae",
    items.to_vec(),
  )
}

fn brew_install_casks_command(items: &[String], force: bool, adopt: bool) -> InstallCommand {
  let mut args = vec!["install".into(), "--cask".into()];
  if force {
    args.push("--force".into());
  }
  if adopt {
    args.push("--adopt".into());
  }
  args.extend(items.iter().cloned());
  InstallCommand::new(
    "brew",
    args,
    "install cask",
    "installing Homebrew casks",
    items.to_vec(),
  )
}

/// force casks
pub const FORCE_CASKS_SETTING: &str = "force_casks";
/// adopt casks to deal with previously installed apps
pub const ADOPT_CASKS_SETTING: &str = "adopt_casks";
/// Automatically trust taps
pub const AUTO_TRUST_TAPS_SETTING: &str = "auto_trust_taps";

/// The string that identifies the list of taps to install
pub const TAP_SETTING: &str = "tap";
/// The string that identifies the list of formulae to install
pub const FORMULA_SETTING: &str = "formula";
/// The string that identifies the list of casks to install
pub const CASK_SETTING: &str = "cask";

/// Default settings for [`BrewAction`].
#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
pub struct BrewDefaults {
  /// Passes `--force` to `brew install --cask`.
  pub force_casks: bool,
  /// Passes `--adopt` to `brew install --cask`.
  pub adopt_casks: bool,
  /// Automatically runs `brew trust` on custom taps.
  pub auto_trust_taps: bool,
  /// Skips actions if running in a CI environment.
  pub skip_in_ci: bool,
}

impl BrewDefaults {
  /// Applies default overrides from a YAML hash.
  pub fn apply_yaml(&mut self, yaml: &StrictYaml) -> Result<(), DotfilesError> {
    process_yaml_hash_until_first_err(yaml, |key, value| match key.as_str() {
      FORCE_CASKS_SETTING => {
        self.force_casks = parse_as_boolean(value)?;
        Ok(())
      }
      ADOPT_CASKS_SETTING => {
        self.adopt_casks = parse_as_boolean(value)?;
        Ok(())
      }
      AUTO_TRUST_TAPS_SETTING => {
        self.auto_trust_taps = parse_as_boolean(value)?;
        Ok(())
      }
      SKIP_IN_CI_SETTING => {
        self.skip_in_ci = parse_as_boolean(value)?;
        Ok(())
      }
      _ => Err(DotfilesError::from(
        format!("Action type `brew` could not parse settings, unknown setting: {key}"),
        ErrorType::InconsistentConfigurationError,
      )),
    })
  }
}

/// [BrewAction] Installs software using homebrew.
#[derive(Eq, PartialEq, Debug, Getters, CopyGetters)]
pub struct BrewAction {
  /// Skips this action if it is running in a CI environment.
  skip_in_ci: bool,
  /// Passes `--force` to `brew install --cask`.
  #[getset(get_copy = "pub")]
  force_casks: bool,
  /// Passes `--adopt` to `brew install --cask` to prevent the install failure
  /// when the app is already installed before the cask install.
  #[getset(get_copy = "pub")]
  adopt_casks: bool,
  /// Automatically run `brew trust` on any custom taps.
  #[getset(get_copy = "pub")]
  auto_trust_taps: bool,
  /// List of repositories to tap into using `brew tap`.
  #[getset(get = "pub")]
  taps: Vec<String>,
  /// List of brew formulae to `brew install`, usually command line tools.
  #[getset(get = "pub")]
  formulae: Vec<String>,

  /// List of casks to install. Casks usually are macOS apps with some sort of UI or framework
  /// dependencies.
  #[getset(get = "pub")]
  casks: Vec<String>,

  #[cfg(target_os = "macos")]
  /// List of Mac OS apps to install from the App Store
  #[getset(get = "pub")]
  mas_apps: Vec<MacAppStoreItem>,
}
impl BrewAction {
  /// Constructs a new [BrewAction]
  #[allow(clippy::too_many_arguments)]
  pub fn new(
    skip_in_ci: bool,
    force_casks: bool,
    adopt_casks: bool,
    auto_trust_taps: bool,
    taps: Vec<String>,
    formulae: Vec<String>,
    casks: Vec<String>,
    #[cfg(target_os = "macos")] mas_apps: Vec<MacAppStoreItem>,
  ) -> Self {
    let action = BrewAction {
      skip_in_ci,
      force_casks,
      adopt_casks,
      auto_trust_taps,
      taps,
      formulae,
      casks,
      #[cfg(target_os = "macos")]
      mas_apps,
    };
    trace!("Creating new {action:?}");
    action
  }
}

impl Action for BrewAction {
  fn execute(&self) -> Result<(), DotfilesError> {
    for tap in &self.taps {
      if self.auto_trust_taps {
        brew_trust_command(tap).execute()?;
      }
      brew_tap_command(tap).execute()?;
    }
    if !self.formulae.is_empty() {
      brew_install_formulae_command(&self.formulae).execute()?;
    }
    if !self.casks.is_empty() {
      brew_install_casks_command(&self.casks, self.force_casks(), self.adopt_casks()).execute()?;
    }
    #[cfg(target_os = "macos")]
    if !self.mas_apps.is_empty() {
      mas_install_command(&self.mas_apps).execute()?;
    }
    Ok(())
  }

  fn skip_in_ci(&self) -> bool {
    self.skip_in_ci
  }

  fn generate_script(&self) -> Result<Vec<String>, DotfilesError> {
    let mut commands = Vec::new();
    for tap in &self.taps {
      if self.auto_trust_taps {
        commands.push(brew_trust_command(tap).to_shell_command());
      }
      commands.push(brew_tap_command(tap).to_shell_command());
    }
    if !self.formulae.is_empty() {
      commands.push(brew_install_formulae_command(&self.formulae).to_shell_command());
    }
    if !self.casks.is_empty() {
      commands.push(
        brew_install_casks_command(&self.casks, self.force_casks(), self.adopt_casks())
          .to_shell_command(),
      );
    }
    #[cfg(target_os = "macos")]
    if !self.mas_apps.is_empty() {
      let app_names: Vec<String> = self
        .mas_apps
        .iter()
        .map(|item| format!("{} ({})", item.name(), item.id()))
        .collect();
      commands.push(format!("# Mac App Store: {}", app_names.join(", ")));
      commands.push(mas_install_command(&self.mas_apps).to_shell_command());
    }
    Ok(commands)
  }
}

/// Static parsing function to build a list of BrewActions from YAML and defaults context
pub fn parse_action_list(
  defaults: &BrewDefaults,
  yaml: &StrictYaml,
  _current_dir: &Path,
) -> Result<Vec<BrewAction>, DotfilesError> {
  let force_casks =
    get_optional_boolean_from_yaml_hash(FORCE_CASKS_SETTING, yaml)?.unwrap_or(defaults.force_casks);
  let adopt_casks =
    get_optional_boolean_from_yaml_hash(ADOPT_CASKS_SETTING, yaml)?.unwrap_or(defaults.adopt_casks);
  let auto_trust_taps = get_optional_boolean_from_yaml_hash(AUTO_TRUST_TAPS_SETTING, yaml)?
    .unwrap_or(defaults.auto_trust_taps);
  let skip_in_ci =
    get_optional_boolean_from_yaml_hash(SKIP_IN_CI_SETTING, yaml)?.unwrap_or(defaults.skip_in_ci);
  let taps = get_optional_string_array_from_yaml_hash(TAP_SETTING, yaml)?;
  let formulae = get_optional_string_array_from_yaml_hash(FORMULA_SETTING, yaml)?;
  let casks = get_optional_string_array_from_yaml_hash(CASK_SETTING, yaml)?;
  #[cfg(target_os = "macos")]
  let mas_apps = process_value_from_yaml_hash("mas", yaml, |mas_yaml| {
    fold_hash_until_first_err(
      mas_yaml,
      Ok(Vec::<MacAppStoreItem>::new()),
      |key, val| {
        Ok((
          val
            .to_owned()
            .into_string()
            .ok_or(DotfilesError::from_wrong_yaml(
              "Mac App Store app ID is not a string as expected".into(),
              val.to_owned(),
              StrictYaml::String("".into()),
            ))
            .and_then(|id| {
              id.parse::<i64>().map_err(|_| {
                DotfilesError::from(
                  format!("{id} is not a valid Mac App Store app id"),
                  ErrorType::InconsistentConfigurationError,
                )
              })
            })?,
          key,
        ))
      },
      |mut list, item| {
        list.push(MacAppStoreItem::from(item));
        Ok(list)
      },
    )
  })
  .map_or_else(
    |err| {
      if err.is_missing_config("mas") {
        Ok(Vec::new())
      } else {
        Err(err)
      }
    },
    Ok,
  )?;

  Ok(vec![BrewAction::new(
    skip_in_ci,
    force_casks,
    adopt_casks,
    auto_trust_taps,
    taps,
    formulae,
    casks,
    #[cfg(target_os = "macos")]
    mas_apps,
  )])
}
