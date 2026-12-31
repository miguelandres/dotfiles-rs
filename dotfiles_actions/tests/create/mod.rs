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

use std::path::PathBuf;

use dotfiles_actions::create::{CreateDefaults, FakeCreateAction};
use dotfiles_core::{action::Action, error::DotfilesError};
use filesystem::{FakeFileSystem, FileSystem};

use crate::utils::{EnvGuard, check_action_fail, read_test_yaml, setup_fs};

#[test]
fn skip_in_ci_is_respected() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  let mut env = EnvGuard::lock();
  env.set("DOTFILES_TESTING_ENV_VAR", "true");
  env.set("TESTING_ONLY_FAKE_CI", "true");
  let action = FakeCreateAction::new(
    fs.clone(),
    true,
    String::from("/home/user/target"),
    true,
    PathBuf::from("/home/user"),
  );
  action.check_conditions_and_execute()?;
  assert!(!fs.is_dir("/home/user/target"));

  env.remove("TESTING_ONLY_FAKE_CI");
  action.check_conditions_and_execute()?;
  assert!(fs.is_dir("/home/user/target"));
  Ok(())
}

#[test]
fn create_dir_fails_on_nonexistent_path() {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  let action = FakeCreateAction::new(
    fs.clone(),
    false,
    String::from("/home/user/nonexistent_path/target"),
    false,
    PathBuf::from("/home/user"),
  );
  check_action_fail(
    &action,
    format!(
      "Could create directory in nonexistent path, {}",
      action.directory()
    ),
  );
}

#[test]
fn create_dir_succeeds() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  let action = FakeCreateAction::new(
    fs.clone(),
    false,
    String::from("/home/user/target"),
    false,
    PathBuf::from("/home/user"),
  );
  action.execute()
}

#[test]
fn create_relative_dir_succeeds() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  let action = FakeCreateAction::new(
    fs.clone(),
    false,
    String::from("target"),
    false,
    PathBuf::from("/home/user"),
  );
  action.execute()
}

#[test]
fn create_dir_fails_on_readonly_dir() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  let action = FakeCreateAction::new(
    fs.clone(),
    false,
    String::from("/system/target"),
    false,
    PathBuf::from("/home/user"),
  );
  check_action_fail(
    &action,
    format!(
      "Could create directory in readonly path {}",
      action.directory()
    ),
  );
  Ok(())
}

#[test]
fn force_create_dir_succeeds_on_nonexistent_path() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  let action = FakeCreateAction::new(
    fs.clone(),
    false,
    String::from("/home/user/nonexistent_path/target"),
    true,
    PathBuf::from("/home/user"),
  );
  action.execute()
}

#[test]
fn force_create_dir_succeeds() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  let action = FakeCreateAction::new(
    fs.clone(),
    false,
    String::from("/home/user/target"),
    true,
    PathBuf::from("/home/user"),
  );
  action.execute()
}

#[test]
fn force_create_dir_fails_on_readonly_dir() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  let action = FakeCreateAction::new(
    fs.clone(),
    false,
    String::from("/system/target"),
    true,
    PathBuf::from("/home/user"),
  );
  check_action_fail(
    &action,
    format!(
      "Could create directory in readonly path {}",
      action.directory()
    ),
  );
  Ok(())
}

#[test]
fn create_action_parsed_from_single_dir_name() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  let default_settings = CreateDefaults::default();
  let yaml = read_test_yaml("actions/create/plain_directory_name.yaml")
    .unwrap()
    .pop()
    .unwrap();

  let action = dotfiles_actions::create::parse_action::<FakeFileSystem>(
    fs.clone(),
    &default_settings,
    &yaml,
    &PathBuf::from("/home/user"),
  )?;
  assert_eq!(action.directory(), "directory");
  assert!(!action.create_parent_dirs());

  action.execute()
}

#[test]
fn create_action_parsed_from_full_action() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  let default_settings = CreateDefaults::default();
  let yaml = read_test_yaml("actions/create/full_action.yaml")
    .unwrap()
    .pop()
    .unwrap();
  let action = dotfiles_actions::create::parse_action::<FakeFileSystem>(
    fs.clone(),
    &default_settings,
    &yaml,
    &PathBuf::from("/home/user"),
  )?;
  assert_eq!(action.directory(), "some/dir");
  assert!(action.create_parent_dirs());
  action.execute()
}

#[test]
fn create_action_rejects_unknown_keys() {
  use strict_yaml_rust::StrictYamlLoader;

  let fs = FakeFileSystem::new();
  let docs = StrictYamlLoader::load_from_str("dir: some/dir\nforce: true\n").unwrap();
  let err = dotfiles_actions::create::parse_action(
    fs,
    &CreateDefaults::default(),
    &docs[0],
    &PathBuf::from("/home/user"),
  )
  .unwrap_err();
  assert!(err.is_inconsistent_config(), "unexpected error: {err}");
  assert!(err.message().contains("force"));
}

#[test]
fn create_action_generates_script() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  let action = FakeCreateAction::new(
    fs.clone(),
    false,
    String::from("sub/target"),
    false,
    PathBuf::from("/home/user"),
  );
  assert_eq!(
    action.generate_script()?,
    vec![
      [
        "if [ ! -d sub/target ]; then",
        "  log_step 'Creating directory sub/target'",
        "  mkdir sub/target",
        "fi",
      ]
      .join("\n")
    ]
  );

  let parent_action = FakeCreateAction::new(
    fs.clone(),
    true,
    String::from("~/my dir/target"),
    true,
    PathBuf::from("/home/user"),
  );
  assert_eq!(
    parent_action.generate_script_with_conditions()?,
    vec![
      "if ! is_running_in_ci; then",
      "  if [ ! -d \"$HOME\"/'my dir/target' ]; then",
      "    log_step 'Creating directory ~/my dir/target'",
      "    mkdir -p \"$HOME\"/'my dir/target'",
      "  fi",
      "fi"
    ]
  );
  Ok(())
}

#[test]
fn create_dir_is_idempotent() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;

  let plain = FakeCreateAction::new(
    fs.clone(),
    false,
    String::from("/home/user/target"),
    false,
    PathBuf::from("/home/user"),
  );
  plain.execute()?;
  plain.execute()?;
  assert!(fs.is_dir("/home/user/target"));

  let nested = FakeCreateAction::new(
    fs.clone(),
    false,
    String::from("/home/user/a/b/c"),
    true,
    PathBuf::from("/home/user"),
  );
  nested.execute()?;
  nested.execute()?;
  assert!(fs.is_dir("/home/user/a/b/c"));
  Ok(())
}

#[test]
fn create_dir_fails_when_regular_file_exists() {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_file("/home/user/existing_file", "hello").unwrap();

  let plain = FakeCreateAction::new(
    fs.clone(),
    false,
    String::from("/home/user/existing_file"),
    false,
    PathBuf::from("/home/user"),
  );
  check_action_fail(&plain, "Should fail when a file already exists".into());

  let with_parents = FakeCreateAction::new(
    fs,
    false,
    String::from("/home/user/existing_file"),
    true,
    PathBuf::from("/home/user"),
  );
  check_action_fail(
    &with_parents,
    "Should fail with create_parent_dirs when a file already exists".into(),
  );
}

#[cfg(unix)]
#[test]
fn create_script_is_idempotent_in_zsh() -> Result<(), DotfilesError> {
  use std::process::Command;

  let tmp_dir = tempfile::tempdir().unwrap();
  let tmp = tmp_dir.path();

  let fs = FakeFileSystem::new();
  let plain = FakeCreateAction::new(
    fs.clone(),
    false,
    String::from("plain_dir"),
    false,
    tmp.to_path_buf(),
  );
  let nested = FakeCreateAction::new(
    fs,
    false,
    String::from("nested/sub dir"),
    true,
    tmp.to_path_buf(),
  );

  let mut lines = vec![
    "#!/bin/zsh".to_owned(),
    "set -eu".to_owned(),
    dotfiles_core::shell::log_step_shell_function(),
  ];
  lines.extend(plain.generate_script()?);
  lines.extend(nested.generate_script()?);
  let script = lines.join("\n");

  for run in 1..=2 {
    let out = Command::new("zsh")
      .arg("-c")
      .arg(&script)
      .current_dir(tmp)
      .output()
      .unwrap();
    assert!(
      out.status.success(),
      "create script failed on run {run}: {}",
      String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    if run == 1 {
      assert!(stdout.contains("Creating directory plain_dir"));
      assert!(stdout.contains("Creating directory nested/sub dir"));
    } else {
      assert!(
        stdout.is_empty(),
        "expected no output on run 2, got: {stdout}"
      );
    }
  }
  assert!(tmp.join("plain_dir").is_dir());
  assert!(tmp.join("nested/sub dir").is_dir());

  Ok(())
}
