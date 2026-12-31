#![cfg(test)]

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

use std::path::{Path, PathBuf};

use dotfiles_actions::exec::{ExecAction, ExecDefaults};
use dotfiles_core::{action::Action, error::DotfilesError, shell::shell_escape};

use crate::utils::{EnvGuard, TempDir, check_action_fail, read_test_yaml};

#[test]
fn skip_in_ci_is_respected() -> Result<(), DotfilesError> {
  let mut env = EnvGuard::lock();
  env.set("DOTFILES_TESTING_ENV_VAR", "true");
  env.set("TESTING_ONLY_FAKE_CI", "true");

  let temp_dir = TempDir::new("dotfiles_exec_skip_in_ci");
  let target_dir = temp_dir.path().join("created_dir");
  let escaped_target = shell_escape(target_dir.to_str().unwrap());

  let action = ExecAction::new(
    true,
    format!("mkdir {escaped_target}"),
    None,
    false,
    Path::new("/"),
  );
  action.check_conditions_and_execute()?;
  assert!(!target_dir.exists());

  env.remove("TESTING_ONLY_FAKE_CI");
  let check_action = ExecAction::new(
    true,
    format!("ls -la {escaped_target}"),
    None,
    false,
    Path::new("/"),
  );
  check_action_fail(
    &check_action,
    "Action must fail since that dir should not exist, since the previous run should have skipped creation.".to_owned(),
  );

  action.check_conditions_and_execute()?;
  assert!(target_dir.is_dir());
  Ok(())
}

#[test]
fn failed_command_returns_error() {
  let action = ExecAction::new(
    false,
    "exit 1".into(),
    None,
    false,
    PathBuf::from("/").as_path(),
  );
  check_action_fail(
    &action,
    "An error was expected when exit 1 was called but no error was returned".to_string(),
  );
}

#[test]
fn exec_succeeds() -> Result<(), DotfilesError> {
  let action = ExecAction::new(
    false,
    "exit 0".into(),
    None,
    false,
    PathBuf::from("/").as_path(),
  );
  action.execute()
}

#[test]
fn parse_list_of_execs() -> Result<(), DotfilesError> {
  let default_settings = ExecDefaults::default();
  let yaml = read_test_yaml("actions/exec/exec_list.yaml")
    .unwrap()
    .pop()
    .unwrap();

  let actions = dotfiles_core::yaml_util::map_yaml_array(&yaml, |yaml_item| {
    dotfiles_actions::exec::parse_action(&default_settings, yaml_item, &PathBuf::from("/home/user"))
  })?;
  assert_eq!(actions.len(), 3);
  assert_eq!(
    actions[0],
    ExecAction::new(
      false,
      r#"echo "hello world""#.into(),
      None,
      false,
      &PathBuf::from("/home/user"),
    )
  );
  assert_eq!(
    actions[1],
    ExecAction::new(
      false,
      r#"sleep 5"#.into(),
      Some(String::from("waste some time")),
      true,
      &PathBuf::from("/home/user"),
    )
  );
  assert_eq!(
    actions[2],
    ExecAction::new(
      false,
      r#"ls"#.into(),
      None,
      false,
      &PathBuf::from("/home/user"),
    )
  );
  Ok(())
}

#[test]
fn exec_action_rejects_unknown_keys() {
  use strict_yaml_rust::StrictYamlLoader;

  let docs = StrictYamlLoader::load_from_str("cmd: echo hi\nskip_ci: true\n").unwrap();
  let err = dotfiles_actions::exec::parse_action(
    &ExecDefaults::default(),
    &docs[0],
    Path::new("/home/user"),
  )
  .unwrap_err();
  assert!(err.is_inconsistent_config(), "unexpected error: {err}");
  assert!(err.message().contains("skip_ci"));
}

#[test]
fn exec_action_generates_script() -> Result<(), DotfilesError> {
  let action = ExecAction::new(
    true,
    "echo hi".into(),
    Some("Say hello".into()),
    true,
    &PathBuf::from("/home/user"),
  );
  assert_eq!(
    action.generate_script_with_conditions()?,
    vec![
      "if ! is_running_in_ci; then",
      "  printf '%s\\n' 'Say hello'",
      "  printf 'Running command: %s\\n' 'echo hi'",
      "  zsh -c 'echo hi'",
      "fi",
    ]
  );
  Ok(())
}

#[cfg(unix)]
#[test]
fn exec_runs_in_zsh_with_current_dir_and_handles_signal_termination() {
  let temp_dir = TempDir::new("dotfiles_exec_special");
  let tricky_dir = temp_dir.path().join("dir with spaces and $HOME 'quotes'");
  std::fs::create_dir_all(&tricky_dir).unwrap();

  // Verify execution runs under zsh (not /bin/sh) inside `current_dir`
  let zsh_action = ExecAction::new(
    false,
    r#"arr=(first second) && [[ -n "$ZSH_VERSION" && "${arr[2]}" == "second" ]] && touch zsh_ran"#
      .into(),
    None,
    false,
    &tricky_dir,
  );
  assert!(zsh_action.execute().is_ok());
  assert!(tricky_dir.join("zsh_ran").is_file());

  // Verify nonexistent current_dir fails cleanly even when command contains `;` or `||`
  let missing_dir = temp_dir.path().join("does_not_exist");
  let missing_dir_action =
    ExecAction::new(false, "false || true".into(), None, false, &missing_dir);
  assert!(missing_dir_action.execute().is_err());

  let killed_action = ExecAction::new(false, "kill -9 $$".into(), None, false, Path::new("/"));
  assert!(killed_action.execute().is_err());
}
