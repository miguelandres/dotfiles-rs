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
use crate::utils::FakeAptEnv;
use crate::utils::read_test_yaml;

use dotfiles_actions::apt::AptDefaults;
use dotfiles_core::{Action, error::DotfilesError};

#[test]
fn apt_action_parsed() -> Result<(), DotfilesError> {
  let default_settings = AptDefaults::default();
  let yaml = read_test_yaml("actions/apt/plain_functional.yaml")
    .unwrap()
    .pop()
    .unwrap();
  let mut actions = dotfiles_actions::apt::parse_action_list(
    &default_settings,
    &yaml,
    &PathBuf::from("/home/user"),
  )?;
  let action = actions.pop().unwrap();
  assert_eq!(action.packages().to_owned(), Vec::from(["fzf", "zsh",]));
  Ok(())
}

#[test]
fn apt_action_generates_script() -> Result<(), DotfilesError> {
  let single = dotfiles_actions::apt::AptAction::new(false, vec!["fzf".into()]);
  assert_eq!(
    single.generate_script()?,
    vec![
      [
        "if [ \"$(dpkg-query -W -f='${Status}' fzf 2>/dev/null || true)\" != 'install ok installed' ]; then",
        "  printf '%s\\n' 'Installing apt package: fzf'",
        "  sudo apt install -y fzf",
        "fi",
      ]
      .join("\n")
    ]
  );

  let action = dotfiles_actions::apt::AptAction::new(false, vec!["fzf".into(), "zsh".into()]);
  assert_eq!(
    action.generate_script()?,
    vec![
      [
        "_installed_packages=\"$(dpkg-query -W -f='${Package}\\t${Status}\\n' fzf zsh 2>/dev/null | awk -F '\\t' '$2 == \"install ok installed\" {print $1}' || true)\"",
        "_missing_packages=()",
        "for _pkg in fzf zsh; do",
        "  printf '%s\\n' \"$_installed_packages\" | grep -qxF -- \"$_pkg\" || _missing_packages+=(\"$_pkg\")",
        "done",
        "if [ \"${#_missing_packages[@]}\" -gt 0 ]; then",
        "  printf 'Installing apt packages: %s\\n' \"${_missing_packages[*]}\"",
        "  sudo apt install -y \"${_missing_packages[@]}\"",
        "fi",
      ]
      .join("\n")
    ]
  );

  let empty = dotfiles_actions::apt::AptAction::new(true, vec![]);
  assert!(empty.generate_script_with_conditions()?.is_empty());
  Ok(())
}

#[cfg(unix)]
#[test]
fn apt_generated_script_is_idempotent_in_zsh() -> Result<(), DotfilesError> {
  use std::fs;
  use std::process::Command;

  let env = FakeAptEnv::new("dotfiles_apt_idem");
  let action = dotfiles_actions::apt::AptAction::new(false, vec!["fzf".into(), "zsh".into()]);
  let mut lines = vec!["#!/bin/zsh".to_owned(), "set -eu".to_owned()];
  lines.extend(action.generate_script()?);
  let script = lines.join("\n");
  let path_env = env.path_env();

  for run in 1..=2 {
    let out = Command::new("zsh")
      .arg("-c")
      .arg(&script)
      .env("PATH", &path_env)
      .output()
      .unwrap();
    assert!(
      out.status.success(),
      "apt script failed on run {run}: {}",
      String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    if run == 1 {
      assert!(stdout.contains("Installing apt packages: fzf zsh"));
    } else {
      assert!(!stdout.contains("Installing apt packages:"));
    }
  }

  let log = fs::read_to_string(env.state_dir.join("apt.log")).unwrap();
  assert_eq!(log.lines().count(), 2);
  Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn apt_execute_is_idempotent_with_fake_binaries() -> Result<(), DotfilesError> {
  use std::fs;

  let env = FakeAptEnv::new("dotfiles_apt_exec_idem");
  let _path_guard = crate::utils::prepend_to_path(&env.bin_dir);

  let action = dotfiles_actions::apt::AptAction::new(false, vec!["fzf".into(), "zsh".into()]);
  action.execute()?;
  action.execute()?;

  let log = fs::read_to_string(env.state_dir.join("apt.log")).unwrap();
  assert_eq!(log.lines().count(), 2);
  Ok(())
}

#[test]
fn apt_action_rejects_unknown_keys() {
  use strict_yaml_rust::StrictYamlLoader;

  let docs = StrictYamlLoader::load_from_str("packages:\n  - fzf\n").unwrap();
  let err = dotfiles_actions::apt::parse_action_list(
    &AptDefaults::default(),
    &docs[0],
    &PathBuf::from("/home/user"),
  )
  .unwrap_err();
  assert!(err.is_inconsistent_config(), "unexpected error: {err}");
  assert!(err.message().contains("packages"));
}

#[cfg(not(target_os = "linux"))]
#[test]
fn apt_execute_returns_unsupported_os_error() {
  let action = dotfiles_actions::apt::AptAction::new(false, vec!["fzf".into()]);
  let err = action.execute().unwrap_err();
  assert!(err.is_unsupported_os(), "unexpected error: {err}");
}
