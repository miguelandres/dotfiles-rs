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

use crate::install_command::InstallCommand;
use dotfiles_core::error::{DotfilesError, ErrorType};
use dotfiles_core::shell::shell_escape;
use dotfiles_core::yaml_util::{
  fold_hash_until_first_err, get_optional_boolean_from_yaml_hash,
  get_optional_string_array_from_yaml_hash, parse_as_boolean, process_value_from_yaml_hash,
  process_yaml_hash_until_first_err, validate_yaml_hash_keys,
};
use dotfiles_core::{Action, action::SKIP_IN_CI_SETTING};
use getset::{CopyGetters, Getters};
#[cfg(any(target_os = "linux", target_os = "macos"))]
use log::debug;
use log::trace;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::collections::HashSet;
use std::fmt::Display;
use std::path::Path;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::process::Command;
use strict_yaml_rust::StrictYaml;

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

impl From<(i64, String)> for MacAppStoreItem {
  fn from(value: (i64, String)) -> Self {
    MacAppStoreItem {
      id: value.0,
      name: value.1,
    }
  }
}

impl Display for MacAppStoreItem {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "id: {}, name: {}", self.id, self.name)
  }
}

/// Builds the `mas install` [`InstallCommand`] for the given Mac App Store items.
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
/// The string that identifies the map of Mac App Store apps to install
pub const MAS_SETTING: &str = "mas";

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

fn validate_cask_options(force_casks: bool, adopt_casks: bool) -> Result<(), DotfilesError> {
  if force_casks && adopt_casks {
    return Err(DotfilesError::from(
      format!(
        "Action type `brew` cannot enable both `{FORCE_CASKS_SETTING}` and `{ADOPT_CASKS_SETTING}` at the same time"
      ),
      ErrorType::InconsistentConfigurationError,
    ));
  }
  Ok(())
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
    })?;
    validate_cask_options(self.force_casks, self.adopt_casks)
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
    mas_apps: Vec<MacAppStoreItem>,
  ) -> Self {
    let action = BrewAction {
      skip_in_ci,
      force_casks,
      adopt_casks,
      auto_trust_taps,
      taps,
      formulae,
      casks,
      mas_apps,
    };
    trace!("Creating new {action:?}");
    action
  }
}

fn normalize_tap_name(tap: &str) -> String {
  let lower = tap.to_ascii_lowercase();
  if let Some((user, repo)) = lower.split_once('/') {
    let repo = repo.strip_prefix("homebrew-").unwrap_or(repo);
    format!("{user}/{repo}")
  } else {
    lower
  }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn installed_brew_taps() -> HashSet<String> {
  let Ok(output) = Command::new("brew").arg("tap").output() else {
    return HashSet::new();
  };
  if !output.status.success() {
    return HashSet::new();
  }
  String::from_utf8_lossy(&output.stdout)
    .lines()
    .map(str::trim)
    .filter(|line| !line.is_empty())
    .map(normalize_tap_name)
    .collect()
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn installed_brew_items(kind_flag: &str) -> HashSet<String> {
  let Ok(output) = Command::new("brew")
    .args(["list", kind_flag, "-1"])
    .output()
  else {
    return HashSet::new();
  };
  if !output.status.success() {
    return HashSet::new();
  }
  String::from_utf8_lossy(&output.stdout)
    .lines()
    .map(str::trim)
    .filter(|line| !line.is_empty())
    .map(ToOwned::to_owned)
    .collect()
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn is_brew_item_installed(item: &str, installed: &HashSet<String>) -> bool {
  let short_name = item.rsplit('/').next().unwrap_or(item);
  installed.contains(short_name)
}

#[cfg(target_os = "macos")]
fn installed_mas_app_ids() -> Option<HashSet<i64>> {
  let output = Command::new("mas").arg("list").output().ok()?;
  if !output.status.success() {
    return None;
  }
  let stdout = String::from_utf8_lossy(&output.stdout);
  let ids = stdout
    .lines()
    .filter_map(|line| line.split_whitespace().next()?.parse::<i64>().ok())
    .collect();
  Some(ids)
}

fn brew_taps_script(taps: &[String], auto_trust_taps: bool) -> String {
  if taps.len() == 1 {
    let tap = &taps[0];
    let normalized = shell_escape(&normalize_tap_name(tap));
    let mut lines = vec![format!(
      "if ! brew tap 2>/dev/null | grep -qxFi -- {normalized}; then"
    )];
    if auto_trust_taps {
      lines.push(format!(
        "  printf '%s\\n' {}",
        shell_escape(&format!("Trusting Homebrew tap: {tap}"))
      ));
      lines.push(format!("  {}", brew_trust_command(tap).to_shell_command()));
    }
    lines.push(format!(
      "  printf '%s\\n' {}",
      shell_escape(&format!("Tapping Homebrew tap: {tap}"))
    ));
    lines.push(format!("  {}", brew_tap_command(tap).to_shell_command()));
    lines.push("fi".to_owned());
    return lines.join("\n");
  }
  let mut lines = vec!["_installed_taps=\"$(brew tap 2>/dev/null || true)\"".to_owned()];
  for tap in taps {
    let normalized = shell_escape(&normalize_tap_name(tap));
    lines.push(format!(
      "if ! printf '%s\\n' \"$_installed_taps\" | grep -qxFi -- {normalized}; then"
    ));
    if auto_trust_taps {
      lines.push(format!(
        "  printf '%s\\n' {}",
        shell_escape(&format!("Trusting Homebrew tap: {tap}"))
      ));
      lines.push(format!("  {}", brew_trust_command(tap).to_shell_command()));
    }
    lines.push(format!(
      "  printf '%s\\n' {}",
      shell_escape(&format!("Tapping Homebrew tap: {tap}"))
    ));
    lines.push(format!("  {}", brew_tap_command(tap).to_shell_command()));
    lines.push("fi".to_owned());
  }
  lines.join("\n")
}

fn brew_install_formulae_script(items: &[String]) -> String {
  if items.len() == 1 {
    let short_name = shell_escape(items[0].rsplit('/').next().unwrap_or(&items[0]));
    let log_msg = shell_escape(&format!("Installing Homebrew formula: {}", items[0]));
    return [
      format!("if ! brew list --formula -1 2>/dev/null | grep -qxF -- {short_name}; then"),
      format!("  printf '%s\\n' {log_msg}"),
      format!(
        "  {}",
        brew_install_formulae_command(items).to_shell_command()
      ),
      "fi".to_owned(),
    ]
    .join("\n");
  }
  let escaped_items: Vec<String> = items.iter().map(|it| shell_escape(it)).collect();
  [
    "_installed_formulae=\"$(brew list --formula -1 2>/dev/null || true)\"".to_owned(),
    "_missing_formulae=()".to_owned(),
    format!("for _formula in {}; do", escaped_items.join(" ")),
    "  printf '%s\\n' \"$_installed_formulae\" | grep -qxF -- \"${_formula##*/}\" || _missing_formulae+=(\"$_formula\")"
      .to_owned(),
    "done".to_owned(),
    "if [ \"${#_missing_formulae[@]}\" -gt 0 ]; then".to_owned(),
    "  printf 'Installing Homebrew formulae: %s\\n' \"${_missing_formulae[*]}\"".to_owned(),
    "  brew install \"${_missing_formulae[@]}\"".to_owned(),
    "fi".to_owned(),
  ]
  .join("\n")
}

fn brew_install_casks_script(items: &[String], force: bool, adopt: bool) -> String {
  if items.len() == 1 {
    let short_name = shell_escape(items[0].rsplit('/').next().unwrap_or(&items[0]));
    let log_msg = shell_escape(&format!("Installing Homebrew cask: {}", items[0]));
    return [
      format!("if ! brew list --cask -1 2>/dev/null | grep -qxF -- {short_name}; then"),
      format!("  printf '%s\\n' {log_msg}"),
      format!(
        "  {}",
        brew_install_casks_command(items, force, adopt).to_shell_command()
      ),
      "fi".to_owned(),
    ]
    .join("\n");
  }
  let escaped_items: Vec<String> = items.iter().map(|it| shell_escape(it)).collect();
  let mut install_cmd = String::from("brew install --cask");
  if force {
    install_cmd.push_str(" --force");
  }
  if adopt {
    install_cmd.push_str(" --adopt");
  }
  install_cmd.push_str(" \"${_missing_casks[@]}\"");
  [
    "_installed_casks=\"$(brew list --cask -1 2>/dev/null || true)\"".to_owned(),
    "_missing_casks=()".to_owned(),
    format!("for _cask in {}; do", escaped_items.join(" ")),
    "  printf '%s\\n' \"$_installed_casks\" | grep -qxF -- \"${_cask##*/}\" || _missing_casks+=(\"$_cask\")"
      .to_owned(),
    "done".to_owned(),
    "if [ \"${#_missing_casks[@]}\" -gt 0 ]; then".to_owned(),
    "  printf 'Installing Homebrew casks: %s\\n' \"${_missing_casks[*]}\"".to_owned(),
    format!("  {install_cmd}"),
    "fi".to_owned(),
  ]
  .join("\n")
}

fn mas_install_script(items: &[MacAppStoreItem]) -> String {
  if items.len() == 1 {
    let id = items[0].id();
    let log_msg = shell_escape(&format!(
      "Installing from Mac App Store: {} ({})",
      items[0].name(),
      id
    ));
    return [
      format!("if ! mas list 2>/dev/null | awk '{{print $1}}' | grep -qxF -- {id}; then"),
      format!("  printf '%s\\n' {log_msg}"),
      format!("  mas install {id}"),
      "fi".to_owned(),
    ]
    .join("\n");
  }
  let mut lines = vec![
    "_installed_mas=\"$(mas list 2>/dev/null | awk '{print $1}' || true)\"".to_owned(),
    "_missing_mas=()".to_owned(),
    "_missing_mas_names=()".to_owned(),
  ];
  for item in items {
    let id = item.id();
    let label = shell_escape(&format!("{} ({})", item.name(), id));
    lines.push(format!(
      "printf '%s\\n' \"$_installed_mas\" | grep -qxF -- {id} || {{ _missing_mas+=({id}); _missing_mas_names+=({label}); }}"
    ));
  }
  lines.push("if [ \"${#_missing_mas[@]}\" -gt 0 ]; then".to_owned());
  lines.push(
    "  printf 'Installing from Mac App Store: %s\\n' \"${_missing_mas_names[*]}\"".to_owned(),
  );
  lines.push("  mas install \"${_missing_mas[@]}\"".to_owned());
  lines.push("fi".to_owned());
  lines.join("\n")
}

impl Action for BrewAction {
  #[cfg(any(target_os = "linux", target_os = "macos"))]
  fn execute(&self) -> Result<(), DotfilesError> {
    #[cfg(not(target_os = "macos"))]
    {
      if !self.casks.is_empty() {
        return Err(DotfilesError::from(
          "Homebrew casks can only be installed on macOS".to_owned(),
          ErrorType::UnsupportedOsError,
        ));
      }
      if !self.mas_apps.is_empty() {
        return Err(DotfilesError::from(
          "Mac App Store (`mas`) apps can only be installed on macOS".to_owned(),
          ErrorType::UnsupportedOsError,
        ));
      }
    }
    if !self.taps.is_empty() {
      let installed_taps = installed_brew_taps();
      let missing_taps: Vec<&String> = self
        .taps
        .iter()
        .filter(|tap| !installed_taps.contains(&normalize_tap_name(tap)))
        .collect();
      if missing_taps.is_empty() {
        debug!("All Homebrew taps are already tapped, skipping");
      } else {
        for tap in missing_taps {
          if self.auto_trust_taps {
            brew_trust_command(tap).execute()?;
          }
          brew_tap_command(tap).execute()?;
        }
      }
    }
    if !self.formulae.is_empty() {
      let installed_formulae = installed_brew_items("--formula");
      let missing_formulae: Vec<String> = self
        .formulae
        .iter()
        .filter(|formula| !is_brew_item_installed(formula, &installed_formulae))
        .cloned()
        .collect();
      if missing_formulae.is_empty() {
        debug!("All Homebrew formulae are already installed, skipping");
      } else {
        brew_install_formulae_command(&missing_formulae).execute()?;
      }
    }
    #[cfg(target_os = "macos")]
    if !self.casks.is_empty() {
      let installed_casks = installed_brew_items("--cask");
      let missing_casks: Vec<String> = self
        .casks
        .iter()
        .filter(|cask| !is_brew_item_installed(cask, &installed_casks))
        .cloned()
        .collect();
      if missing_casks.is_empty() {
        debug!("All Homebrew casks are already installed, skipping");
      } else {
        brew_install_casks_command(&missing_casks, self.force_casks(), self.adopt_casks())
          .execute()?;
      }
    }
    #[cfg(target_os = "macos")]
    if !self.mas_apps.is_empty() {
      let missing_apps: Vec<MacAppStoreItem> = match installed_mas_app_ids() {
        Some(installed) => self
          .mas_apps
          .iter()
          .filter(|app| !installed.contains(&app.id()))
          .cloned()
          .collect(),
        None => self.mas_apps.clone(),
      };
      if missing_apps.is_empty() {
        debug!("All Mac App Store apps are already installed, skipping");
      } else {
        mas_install_command(&missing_apps).execute()?;
      }
    }
    Ok(())
  }

  #[cfg(not(any(target_os = "linux", target_os = "macos")))]
  fn execute(&self) -> Result<(), DotfilesError> {
    Err(DotfilesError::from(
      "`brew` actions can only be executed on Linux or macOS".to_owned(),
      ErrorType::UnsupportedOsError,
    ))
  }

  fn skip_in_ci(&self) -> bool {
    self.skip_in_ci
  }

  fn generate_script(&self) -> Result<Vec<String>, DotfilesError> {
    let mut commands = Vec::new();
    if !self.taps.is_empty() {
      commands.push(brew_taps_script(&self.taps, self.auto_trust_taps));
    }
    if !self.formulae.is_empty() {
      commands.push(brew_install_formulae_script(&self.formulae));
    }
    if !self.casks.is_empty() {
      commands.push(brew_install_casks_script(
        &self.casks,
        self.force_casks(),
        self.adopt_casks(),
      ));
    }
    if !self.mas_apps.is_empty() {
      let app_names: Vec<String> = self
        .mas_apps
        .iter()
        .map(|item| format!("{} ({})", item.name(), item.id()))
        .collect();
      commands.push(format!("# Mac App Store: {}", app_names.join(", ")));
      commands.push(mas_install_script(&self.mas_apps));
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
  validate_yaml_hash_keys(
    "brew",
    yaml,
    &[
      FORCE_CASKS_SETTING,
      ADOPT_CASKS_SETTING,
      AUTO_TRUST_TAPS_SETTING,
      SKIP_IN_CI_SETTING,
      TAP_SETTING,
      FORMULA_SETTING,
      CASK_SETTING,
      MAS_SETTING,
    ],
  )?;
  let force_casks =
    get_optional_boolean_from_yaml_hash(FORCE_CASKS_SETTING, yaml)?.unwrap_or(defaults.force_casks);
  let adopt_casks =
    get_optional_boolean_from_yaml_hash(ADOPT_CASKS_SETTING, yaml)?.unwrap_or(defaults.adopt_casks);
  validate_cask_options(force_casks, adopt_casks)?;
  let auto_trust_taps = get_optional_boolean_from_yaml_hash(AUTO_TRUST_TAPS_SETTING, yaml)?
    .unwrap_or(defaults.auto_trust_taps);
  let skip_in_ci =
    get_optional_boolean_from_yaml_hash(SKIP_IN_CI_SETTING, yaml)?.unwrap_or(defaults.skip_in_ci);
  let taps = get_optional_string_array_from_yaml_hash(TAP_SETTING, yaml)?;
  let formulae = get_optional_string_array_from_yaml_hash(FORMULA_SETTING, yaml)?;
  let casks = get_optional_string_array_from_yaml_hash(CASK_SETTING, yaml)?;
  let mas_apps = process_value_from_yaml_hash(MAS_SETTING, yaml, |mas_yaml| {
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
    mas_apps,
  )])
}
