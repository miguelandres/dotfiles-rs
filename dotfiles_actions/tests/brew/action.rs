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

use crate::utils::read_test_yaml;

use dotfiles_core::{error::DotfilesError, settings::Settings};

#[test]
fn brew_action_force_casks_parsed() -> Result<(), DotfilesError> {
  let default_settings = Settings::new();
  let yaml = read_test_yaml("directive/brew/force_casks.yaml")
    .unwrap()
    .pop()
    .unwrap();
  let mut actions = dotfiles_actions::brew::action::parse_action_list(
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
    Vec::from([
      "homebrew/cask",
      "homebrew/cask-fonts",
      "miguelandres/homebrew-tap",
      "spotify/public"
    ])
  );
  assert_eq!(action.casks().to_owned(), Vec::from(["firefox"]));
  assert_eq!(action.formulae().to_owned(), Vec::from(["fzf", "zsh"]));
  Ok(())
}

#[test]
fn brew_action_adopt_casks_parsed() -> Result<(), DotfilesError> {
  let default_settings = Settings::new();
  let yaml = read_test_yaml("directive/brew/adopt_casks.yaml")
    .unwrap()
    .pop()
    .unwrap();
  let mut actions = dotfiles_actions::brew::action::parse_action_list(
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
    Vec::from([
      "homebrew/cask",
      "homebrew/cask-fonts",
      "miguelandres/homebrew-tap",
      "spotify/public"
    ])
  );
  assert_eq!(action.casks().to_owned(), Vec::from(["firefox"]));
  assert_eq!(action.formulae().to_owned(), Vec::from(["fzf", "zsh"]));
  Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn brew_action_with_mas_parsed() -> Result<(), DotfilesError> {
  use dotfiles_actions::brew::action::MacAppStoreItem;

  let default_settings = Settings::new();
  let yaml = read_test_yaml("directive/brew/with_mas.yaml")
    .unwrap()
    .pop()
    .unwrap();
  let mut actions = dotfiles_actions::brew::action::parse_action_list(
    &default_settings,
    &yaml,
    &PathBuf::from("/home/user"),
  )?;
  let action = actions.pop().unwrap();
  assert!(action.force_casks());
  assert!(!action.auto_trust_taps());
  assert_eq!(
    action.taps().to_owned(),
    Vec::from([
      "homebrew/cask",
      "homebrew/cask-fonts",
      "miguelandres/homebrew-tap",
      "spotify/public"
    ])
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
  let default_settings = Settings::new();
  let yaml = read_test_yaml("directive/brew/auto_trust_taps.yaml")
    .unwrap()
    .pop()
    .unwrap();
  let mut actions = dotfiles_actions::brew::action::parse_action_list(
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
    Vec::from([
      "homebrew/cask",
      "homebrew/cask-fonts",
      "miguelandres/homebrew-tap",
      "spotify/public"
    ])
  );
  assert_eq!(action.casks().to_owned(), Vec::from(["firefox"]));
  assert_eq!(action.formulae().to_owned(), Vec::from(["fzf", "zsh"]));
  Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn mac_app_store_command_construction() {
  use dotfiles_actions::brew::action::{MacAppStoreCommand, MacAppStoreItem};
  use dotfiles_actions::install_command::InstallCommand;

  let apps = vec![
    MacAppStoreItem::from((123, "Excel".to_owned())),
    MacAppStoreItem::from((155, "Microsoft Word".to_owned())),
  ];

  let command = MacAppStoreCommand::from(apps);

  assert_eq!(
    command.args(),
    &vec!["install".to_string(), "123".to_string(), "155".to_string()]
  );
  assert_eq!(command.action_name(), "mas");
}

#[test]
fn brew_action_generates_script() -> Result<(), DotfilesError> {
  use dotfiles_core::Action;

  let default_settings = Settings::new();
  let yaml = read_test_yaml("directive/brew/auto_trust_taps.yaml")
    .unwrap()
    .pop()
    .unwrap();
  let mut actions = dotfiles_actions::brew::action::parse_action_list(
    &default_settings,
    &yaml,
    &PathBuf::from("/home/user"),
  )?;
  let action = actions.pop().unwrap();
  assert_eq!(
    action.generate_script()?,
    vec![
      "brew trust homebrew/cask",
      "brew tap homebrew/cask",
      "brew trust homebrew/cask-fonts",
      "brew tap homebrew/cask-fonts",
      "brew trust miguelandres/homebrew-tap",
      "brew tap miguelandres/homebrew-tap",
      "brew trust spotify/public",
      "brew tap spotify/public",
      "brew install fzf zsh",
      "brew install --cask firefox",
    ]
  );
  Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn brew_action_with_mas_and_force_casks_generates_script() -> Result<(), DotfilesError> {
  use dotfiles_core::Action;

  let default_settings = Settings::new();
  let yaml = read_test_yaml("directive/brew/with_mas.yaml")
    .unwrap()
    .pop()
    .unwrap();
  let mut actions = dotfiles_actions::brew::action::parse_action_list(
    &default_settings,
    &yaml,
    &PathBuf::from("/home/user"),
  )?;
  let action = actions.pop().unwrap();
  assert_eq!(
    action.generate_script()?,
    vec![
      "brew tap homebrew/cask",
      "brew tap homebrew/cask-fonts",
      "brew tap miguelandres/homebrew-tap",
      "brew tap spotify/public",
      "brew install fzf zsh",
      "brew install --cask --force firefox",
      "# Mac App Store: Excel (123), Microsoft Word (155)",
      "mas install 123 155",
    ]
  );
  Ok(())
}
