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

#![cfg(test)]
use std::path::PathBuf;

#[cfg(unix)]
use crate::utils::FakeBrewEnv;
use crate::utils::read_test_yaml;

use dotfiles_actions::brew::{BrewDefaults, MacAppStoreItem, mas_install_command};
use dotfiles_core::{Action, error::DotfilesError};

#[test]
fn brew_action_force_casks_parsed() -> Result<(), DotfilesError> {
  let default_settings = BrewDefaults::default();
  let yaml = read_test_yaml("actions/brew/force_casks.yaml")
    .unwrap()
    .pop()
    .unwrap();
  let mut actions = dotfiles_actions::brew::parse_action_list(
    &default_settings,
    &yaml,
    &PathBuf::from("/home/user"),
  )?;
  let action = actions.pop().unwrap();
  assert!(!action.adopt_casks());
  assert!(action.force_casks());
  assert!(!action.auto_trust_taps());
  assert_eq!(
    action.taps().to_owned(),
    Vec::from(["miguelandres/homebrew-tap", "spotify/public"])
  );
  assert_eq!(action.casks().to_owned(), Vec::from(["firefox"]));
  assert_eq!(action.formulae().to_owned(), Vec::from(["fzf", "zsh"]));
  Ok(())
}

#[test]
fn brew_action_adopt_casks_parsed() -> Result<(), DotfilesError> {
  let default_settings = BrewDefaults::default();
  let yaml = read_test_yaml("actions/brew/adopt_casks.yaml")
    .unwrap()
    .pop()
    .unwrap();
  let mut actions = dotfiles_actions::brew::parse_action_list(
    &default_settings,
    &yaml,
    &PathBuf::from("/home/user"),
  )?;
  let action = actions.pop().unwrap();
  assert!(action.adopt_casks());
  assert!(!action.force_casks());
  assert!(!action.auto_trust_taps());
  assert_eq!(
    action.taps().to_owned(),
    Vec::from(["miguelandres/homebrew-tap", "spotify/public"])
  );
  assert_eq!(action.casks().to_owned(), Vec::from(["firefox"]));
  assert_eq!(action.formulae().to_owned(), Vec::from(["fzf", "zsh"]));
  Ok(())
}

#[test]
fn brew_action_with_mas_parsed() -> Result<(), DotfilesError> {
  let default_settings = BrewDefaults::default();
  let yaml = read_test_yaml("actions/brew/with_mas.yaml")
    .unwrap()
    .pop()
    .unwrap();
  let mut actions = dotfiles_actions::brew::parse_action_list(
    &default_settings,
    &yaml,
    &PathBuf::from("/home/user"),
  )?;
  let action = actions.pop().unwrap();
  assert!(action.force_casks());
  assert!(!action.auto_trust_taps());
  assert_eq!(
    action.taps().to_owned(),
    Vec::from(["miguelandres/homebrew-tap", "spotify/public"])
  );
  assert_eq!(action.casks().to_owned(), vec!["firefox"]);
  assert_eq!(action.formulae().to_owned(), vec!["fzf", "zsh"]);

  let apps = vec![
    MacAppStoreItem::from((i64::from(123), "Excel".to_owned())),
    MacAppStoreItem::from((i64::from(155), "Microsoft Word".to_owned())),
  ];

  assert_eq!(action.mas_apps().clone(), apps);
  Ok(())
}

#[test]
fn brew_action_auto_trust_taps_parsed() -> Result<(), DotfilesError> {
  let default_settings = BrewDefaults::default();
  let yaml = read_test_yaml("actions/brew/auto_trust_taps.yaml")
    .unwrap()
    .pop()
    .unwrap();
  let mut actions = dotfiles_actions::brew::parse_action_list(
    &default_settings,
    &yaml,
    &PathBuf::from("/home/user"),
  )?;
  let action = actions.pop().unwrap();
  assert!(!action.adopt_casks());
  assert!(!action.force_casks());
  assert!(action.auto_trust_taps());
  assert_eq!(
    action.taps().to_owned(),
    Vec::from(["miguelandres/homebrew-tap", "spotify/public"])
  );
  assert_eq!(action.casks().to_owned(), Vec::from(["firefox"]));
  assert_eq!(action.formulae().to_owned(), Vec::from(["fzf", "zsh"]));
  Ok(())
}

#[test]
fn brew_action_rejects_unknown_keys() {
  use strict_yaml_rust::StrictYamlLoader;

  let docs = StrictYamlLoader::load_from_str("formulae:\n  - fzf\n").unwrap();
  let err = dotfiles_actions::brew::parse_action_list(
    &BrewDefaults::default(),
    &docs[0],
    &PathBuf::from("/home/user"),
  )
  .unwrap_err();
  assert!(err.is_inconsistent_config(), "unexpected error: {err}");
  assert!(err.message().contains("formulae"));
}

#[test]
fn brew_action_rejects_mutually_exclusive_cask_options() {
  use strict_yaml_rust::StrictYamlLoader;

  // Both set directly on the step
  let docs =
    StrictYamlLoader::load_from_str("force_casks: true\nadopt_casks: true\ncask:\n  - firefox\n")
      .unwrap();
  let err = dotfiles_actions::brew::parse_action_list(
    &BrewDefaults::default(),
    &docs[0],
    &PathBuf::from("/home/user"),
  )
  .unwrap_err();
  assert!(err.is_inconsistent_config(), "unexpected error: {err}");

  // One inherited from defaults, the other enabled on the step
  let force_defaults = BrewDefaults {
    force_casks: true,
    ..Default::default()
  };
  let step_adopt = StrictYamlLoader::load_from_str("adopt_casks: true\n").unwrap();
  let inherited_err = dotfiles_actions::brew::parse_action_list(
    &force_defaults,
    &step_adopt[0],
    &PathBuf::from("/home/user"),
  )
  .unwrap_err();
  assert!(
    inherited_err.is_inconsistent_config(),
    "unexpected error: {inherited_err}"
  );

  // Explicitly disabling inherited force_casks while enabling adopt_casks succeeds
  let override_docs =
    StrictYamlLoader::load_from_str("adopt_casks: true\nforce_casks: false\n").unwrap();
  let mut actions = dotfiles_actions::brew::parse_action_list(
    &force_defaults,
    &override_docs[0],
    &PathBuf::from("/home/user"),
  )
  .unwrap();
  let action = actions.pop().unwrap();
  assert!(action.adopt_casks());
  assert!(!action.force_casks());

  // Defaults hash itself rejects having both enabled, while allowing switching via override
  let mut defaults = BrewDefaults {
    force_casks: true,
    ..Default::default()
  };
  assert!(
    defaults
      .apply_yaml(&step_adopt[0])
      .unwrap_err()
      .is_inconsistent_config()
  );
  let mut switched = BrewDefaults {
    force_casks: true,
    ..Default::default()
  };
  switched.apply_yaml(&override_docs[0]).unwrap();
  assert!(switched.adopt_casks);
  assert!(!switched.force_casks);
}

#[test]
fn mac_app_store_command_construction() {
  let apps = vec![
    MacAppStoreItem::from((123, "Excel".to_owned())),
    MacAppStoreItem::from((155, "Microsoft Word".to_owned())),
  ];

  let command = mas_install_command(&apps);

  assert_eq!(command.program(), "mas");
  assert_eq!(
    command.args(),
    &["install".to_string(), "123".to_string(), "155".to_string()]
  );
  assert_eq!(command.action_name(), "mas");
}

#[test]
fn brew_action_generates_script() -> Result<(), DotfilesError> {
  let default_settings = BrewDefaults::default();
  let yaml = read_test_yaml("actions/brew/auto_trust_taps.yaml")
    .unwrap()
    .pop()
    .unwrap();
  let mut actions = dotfiles_actions::brew::parse_action_list(
    &default_settings,
    &yaml,
    &PathBuf::from("/home/user"),
  )?;
  let action = actions.pop().unwrap();
  assert_eq!(
    action.generate_script()?,
    vec![
      [
        "_installed_taps=\"$(brew tap 2>/dev/null || true)\"",
        "if ! printf '%s\\n' \"$_installed_taps\" | grep -qxFi -- miguelandres/tap; then",
        "  printf '%s\\n' 'Trusting Homebrew tap: miguelandres/homebrew-tap'",
        "  brew trust miguelandres/homebrew-tap",
        "  printf '%s\\n' 'Tapping Homebrew tap: miguelandres/homebrew-tap'",
        "  brew tap miguelandres/homebrew-tap",
        "fi",
        "if ! printf '%s\\n' \"$_installed_taps\" | grep -qxFi -- spotify/public; then",
        "  printf '%s\\n' 'Trusting Homebrew tap: spotify/public'",
        "  brew trust spotify/public",
        "  printf '%s\\n' 'Tapping Homebrew tap: spotify/public'",
        "  brew tap spotify/public",
        "fi",
      ]
      .join("\n"),
      [
        "_installed_formulae=\"$(brew list --formula -1 2>/dev/null || true)\"",
        "_missing_formulae=()",
        "for _formula in fzf zsh; do",
        "  printf '%s\\n' \"$_installed_formulae\" | grep -qxF -- \"${_formula##*/}\" || _missing_formulae+=(\"$_formula\")",
        "done",
        "if [ \"${#_missing_formulae[@]}\" -gt 0 ]; then",
        "  printf 'Installing Homebrew formulae: %s\\n' \"${_missing_formulae[*]}\"",
        "  brew install \"${_missing_formulae[@]}\"",
        "fi",
      ]
      .join("\n"),
      [
        "if ! brew list --cask -1 2>/dev/null | grep -qxF -- firefox; then",
        "  printf '%s\\n' 'Installing Homebrew cask: firefox'",
        "  brew install --cask firefox",
        "fi",
      ]
      .join("\n"),
    ]
  );
  Ok(())
}

#[test]
fn brew_action_with_mas_and_force_casks_generates_script() -> Result<(), DotfilesError> {
  let default_settings = BrewDefaults::default();
  let yaml = read_test_yaml("actions/brew/with_mas.yaml")
    .unwrap()
    .pop()
    .unwrap();
  let mut actions = dotfiles_actions::brew::parse_action_list(
    &default_settings,
    &yaml,
    &PathBuf::from("/home/user"),
  )?;
  let action = actions.pop().unwrap();
  assert_eq!(
    action.generate_script()?,
    vec![
      &[
        "_installed_taps=\"$(brew tap 2>/dev/null || true)\"",
        "if ! printf '%s\\n' \"$_installed_taps\" | grep -qxFi -- miguelandres/tap; then",
        "  printf '%s\\n' 'Tapping Homebrew tap: miguelandres/homebrew-tap'",
        "  brew tap miguelandres/homebrew-tap",
        "fi",
        "if ! printf '%s\\n' \"$_installed_taps\" | grep -qxFi -- spotify/public; then",
        "  printf '%s\\n' 'Tapping Homebrew tap: spotify/public'",
        "  brew tap spotify/public",
        "fi",
      ]
      .join("\n"),
      &[
        "_installed_formulae=\"$(brew list --formula -1 2>/dev/null || true)\"",
        "_missing_formulae=()",
        "for _formula in fzf zsh; do",
        "  printf '%s\\n' \"$_installed_formulae\" | grep -qxF -- \"${_formula##*/}\" || _missing_formulae+=(\"$_formula\")",
        "done",
        "if [ \"${#_missing_formulae[@]}\" -gt 0 ]; then",
        "  printf 'Installing Homebrew formulae: %s\\n' \"${_missing_formulae[*]}\"",
        "  brew install \"${_missing_formulae[@]}\"",
        "fi",
      ]
      .join("\n"),
      &[
        "if ! brew list --cask -1 2>/dev/null | grep -qxF -- firefox; then",
        "  printf '%s\\n' 'Installing Homebrew cask: firefox'",
        "  brew install --cask --force firefox",
        "fi",
      ]
      .join("\n"),
      "# Mac App Store: Excel (123), Microsoft Word (155)",
      &[
        "_installed_mas=\"$(mas list 2>/dev/null | awk '{print $1}' || true)\"",
        "_missing_mas=()",
        "_missing_mas_names=()",
        "printf '%s\\n' \"$_installed_mas\" | grep -qxF -- 123 || { _missing_mas+=(123); _missing_mas_names+=('Excel (123)'); }",
        "printf '%s\\n' \"$_installed_mas\" | grep -qxF -- 155 || { _missing_mas+=(155); _missing_mas_names+=('Microsoft Word (155)'); }",
        "if [ \"${#_missing_mas[@]}\" -gt 0 ]; then",
        "  printf 'Installing from Mac App Store: %s\\n' \"${_missing_mas_names[*]}\"",
        "  mas install \"${_missing_mas[@]}\"",
        "fi",
      ]
      .join("\n"),
    ]
  );
  Ok(())
}

#[cfg(unix)]
#[test]
fn brew_generated_script_is_idempotent_in_zsh() -> Result<(), DotfilesError> {
  use dotfiles_actions::brew::BrewAction;
  use std::fs;
  use std::process::Command;
  let env = FakeBrewEnv::new("dotfiles_brew_idem");
  let action = BrewAction::new(
    BrewDefaults {
      force_casks: true,
      auto_trust_taps: true,
      ..Default::default()
    },
    vec!["user/homebrew-tap".into()],
    vec!["fzf".into(), "zsh".into()],
    vec!["firefox".into(), "slack".into()],
    vec![
      MacAppStoreItem::from((123, "Excel".to_owned())),
      MacAppStoreItem::from((155, "Word".to_owned())),
    ],
  );

  let mut lines = vec!["#!/bin/zsh".to_owned(), "set -eu".to_owned()];
  lines.extend(action.generate_script()?);
  let script = lines.join("\n");
  let path_env = env.path_env();

  // Run 1: installs everything without any slow per-package list calls
  let run1 = Command::new("zsh")
    .arg("-c")
    .arg(&script)
    .env("PATH", &path_env)
    .output()
    .unwrap();
  assert!(
    run1.status.success(),
    "brew script failed on run 1: {}",
    String::from_utf8_lossy(&run1.stderr)
  );
  let run1_stdout = String::from_utf8_lossy(&run1.stdout);
  assert!(run1_stdout.contains("Trusting Homebrew tap: user/homebrew-tap"));
  assert!(run1_stdout.contains("Tapping Homebrew tap: user/homebrew-tap"));
  assert!(run1_stdout.contains("Installing Homebrew formulae: fzf zsh"));
  assert!(run1_stdout.contains("Installing Homebrew casks: firefox slack"));
  assert!(run1_stdout.contains("Installing from Mac App Store: Excel (123) Word (155)"));
  let brew_log_after_run1 = fs::read_to_string(env.state_dir.join("brew.log")).unwrap();
  assert!(brew_log_after_run1.contains("install --formula fzf"));
  assert!(brew_log_after_run1.contains("install --formula zsh"));
  assert!(brew_log_after_run1.contains("install --cask firefox"));
  assert!(brew_log_after_run1.contains("install --cask slack"));
  assert_eq!(
    brew_log_after_run1
      .lines()
      .filter(|l| l.starts_with("slow_list "))
      .count(),
    0
  );

  // Run 2: skips taps, trusts, installs, and makes zero slow per-package list calls
  let run2 = Command::new("zsh")
    .arg("-c")
    .arg(&script)
    .env("PATH", &path_env)
    .output()
    .unwrap();
  assert!(
    run2.status.success(),
    "brew script failed on run 2: {}",
    String::from_utf8_lossy(&run2.stderr)
  );
  let run2_stdout = String::from_utf8_lossy(&run2.stdout);
  assert!(!run2_stdout.contains("Trusting Homebrew tap:"));
  assert!(!run2_stdout.contains("Tapping Homebrew tap:"));
  assert!(!run2_stdout.contains("Installing Homebrew formulae:"));
  assert!(!run2_stdout.contains("Installing Homebrew casks:"));
  assert!(!run2_stdout.contains("Installing from Mac App Store:"));
  let brew_log_after_run2 = fs::read_to_string(env.state_dir.join("brew.log")).unwrap();
  assert_eq!(
    brew_log_after_run2
      .lines()
      .filter(|l| l.starts_with("tap "))
      .count(),
    1
  );
  assert_eq!(
    brew_log_after_run2
      .lines()
      .filter(|l| l.starts_with("trust "))
      .count(),
    1
  );
  assert_eq!(
    brew_log_after_run2
      .lines()
      .filter(|l| l.starts_with("install "))
      .count(),
    4
  );
  assert_eq!(
    brew_log_after_run2
      .lines()
      .filter(|l| l.starts_with("slow_list "))
      .count(),
    0
  );

  let mas_log = fs::read_to_string(env.state_dir.join("mas.log")).unwrap();
  assert_eq!(mas_log.lines().count(), 2);

  Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn brew_execute_is_idempotent_with_fake_binaries() -> Result<(), DotfilesError> {
  use dotfiles_actions::brew::BrewAction;
  use std::fs;

  let env = FakeBrewEnv::new("dotfiles_brew_exec_idem");
  let _path_guard = crate::utils::prepend_to_path(&env.bin_dir);

  #[cfg(target_os = "macos")]
  let casks = vec!["firefox".into(), "slack".into()];
  #[cfg(not(target_os = "macos"))]
  let casks = Vec::new();

  #[cfg(target_os = "macos")]
  let mas_apps = vec![
    MacAppStoreItem::from((123, "Excel".to_owned())),
    MacAppStoreItem::from((155, "Word".to_owned())),
  ];
  #[cfg(not(target_os = "macos"))]
  let mas_apps = Vec::new();

  let action = BrewAction::new(
    BrewDefaults {
      force_casks: true,
      auto_trust_taps: true,
      ..Default::default()
    },
    vec!["user/homebrew-tap".into()],
    vec!["fzf".into(), "zsh".into()],
    casks,
    mas_apps,
  );

  // Execute twice: first installs everything, second skips taps/trusts/installs with zero slow_list calls
  action.execute()?;
  action.execute()?;

  let brew_log = fs::read_to_string(env.state_dir.join("brew.log")).unwrap();
  #[cfg(target_os = "macos")]
  let expected_brew_installs = 4;
  #[cfg(not(target_os = "macos"))]
  let expected_brew_installs = 2;
  assert_eq!(
    brew_log.lines().filter(|l| l.starts_with("tap ")).count(),
    1
  );
  assert_eq!(
    brew_log.lines().filter(|l| l.starts_with("trust ")).count(),
    1
  );
  assert_eq!(
    brew_log
      .lines()
      .filter(|l| l.starts_with("install "))
      .count(),
    expected_brew_installs
  );
  assert_eq!(
    brew_log
      .lines()
      .filter(|l| l.starts_with("slow_list "))
      .count(),
    0
  );

  #[cfg(target_os = "macos")]
  {
    let mas_log = fs::read_to_string(env.state_dir.join("mas.log")).unwrap();
    assert_eq!(mas_log.lines().count(), 2);
  }

  Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn brew_execute_with_casks_returns_unsupported_os_error() {
  use dotfiles_actions::brew::BrewAction;

  let action = BrewAction::new(
    BrewDefaults::default(),
    vec![],
    vec![],
    vec!["firefox".into()],
    vec![],
  );
  let err = action.execute().unwrap_err();
  assert!(err.is_unsupported_os(), "unexpected error: {err}");
}

#[cfg(target_os = "linux")]
#[test]
fn brew_execute_with_mas_returns_unsupported_os_error() {
  use dotfiles_actions::brew::BrewAction;

  let action = BrewAction::new(
    BrewDefaults::default(),
    vec![],
    vec![],
    vec![],
    vec![MacAppStoreItem::from((123, "Excel".to_owned()))],
  );
  let err = action.execute().unwrap_err();
  assert!(err.is_unsupported_os(), "unexpected error: {err}");
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
#[test]
fn brew_execute_returns_unsupported_os_error() {
  use dotfiles_actions::brew::BrewAction;

  let action = BrewAction::new(
    BrewDefaults::default(),
    vec![],
    vec!["fzf".into()],
    vec![],
    vec![],
  );
  let err = action.execute().unwrap_err();
  assert!(err.is_unsupported_os(), "unexpected error: {err}");
}
