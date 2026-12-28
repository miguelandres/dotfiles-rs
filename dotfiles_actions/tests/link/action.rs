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

use crate::utils::{check_action_fail, read_test_yaml, setup_fs};
use dotfiles_actions::link::action::default_settings;
use dotfiles_actions::link::action::FakeLinkAction;
use dotfiles_actions::link::action::CREATE_PARENT_DIRS_SETTING;
use dotfiles_actions::link::action::FORCE_SETTING;
use dotfiles_actions::link::action::IGNORE_MISSING_TARGET_SETTING;
use dotfiles_actions::link::action::RELINK_SETTING;
use dotfiles_actions::link::action::RESOLVE_SYMLINK_TARGET_SETTING;

use dotfiles_core::action::SKIP_IN_CI_SETTING;
use dotfiles_core::error::DotfilesError;
use dotfiles_core::settings::initialize_settings_object;
use dotfiles_core::settings::Setting;
use dotfiles_core::Action;
use filesystem::FakeFileSystem;
use filesystem::FileSystem;
use filesystem::UnixFileSystem;

use dotfiles_core::settings::Settings;

use std::env;
use std::path::PathBuf;

#[test]
fn skip_in_ci_is_respected() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  fs.create_dir("/home/user/target").unwrap();
  let mut settings = Settings::new();
  settings.insert(SKIP_IN_CI_SETTING.to_owned(), Setting::Boolean(true));
  env::set_var("DOTFILES_TESTING_ENV_VAR", "true");
  env::set_var("TESTING_ONLY_FAKE_CI", "true");
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target"),
    &settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  action.check_conditions_and_execute()?;
  assert!(fs.get_symlink_src("/home/user/path").is_err());

  env::remove_var("TESTING_ONLY_FAKE_CI");
  action.check_conditions_and_execute()?;
  assert_eq!(
    PathBuf::from("/home/user/target"),
    fs.get_symlink_src("/home/user/path").unwrap()
  );
  env::remove_var("DOTFILES_TESTING_ENV_VAR");
  Ok(())
}

#[test]
fn convert_to_absolute() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  fs.create_dir("/home/user/target").unwrap();
  let settings = Settings::new();

  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("target"),
    &settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  action.check_conditions_and_execute()?;
  assert_eq!(
    PathBuf::from("/home/user/target"),
    fs.get_symlink_src("/home/user/path").unwrap()
  );
  Ok(())
}

#[cfg(unix)]
#[test]
fn handles_tildes() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  env::set_var("HOME", "/home/user");
  fs.create_dir("/home/user/target").unwrap();
  let settings = Settings::new();

  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("~/path"),
    String::from("/home/user/target"),
    &settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  action.check_conditions_and_execute()?;
  assert_eq!(
    PathBuf::from("/home/user/target"),
    fs.get_symlink_src("/home/user/path").unwrap()
  );
  Ok(())
}

#[test]
fn link_fails_on_nonexistent_path() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  let settings = Settings::new();
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/nonexistent_path/path"),
    String::from("/home/user/target"),
    &settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  check_action_fail(
    &action,
    format!(
      "Could create {} pointing to {}, this shouldn't happen since the path doesn't exist",
      action.path(),
      action.target()
    ),
  )
}

#[test]
fn link_succeeds_on_nonexistent_path_with_create_parent_dirs() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  let settings = initialize_settings_object(&[(
    CREATE_PARENT_DIRS_SETTING.to_string(),
    Setting::Boolean(true),
  )]);
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/nonexistent_path/path"),
    String::from("/home/user/target"),
    &settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  action.execute()
}

#[test]
fn link_fails_on_readonly_dir() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/readonly").unwrap();
  fs.set_readonly("/home/user/readonly", true).unwrap();
  let settings = Settings::new();
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/readonly/some"),
    String::from("/home/user"),
    &settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  check_action_fail(
    &action,
    format!(
      "Could create {}, this shouldn't happen since it's in a readonly dir",
      action.path(),
    ),
  )
}

#[test]
fn link_fails_on_nonexistent_target() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  let settings = Settings::new();
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target"),
    &settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  check_action_fail(
    &action,
    format!(
      "Could create {} pointing to {}, this shouldn't happen since the target doesn't exist",
      action.path(),
      action.target()
    ),
  )
}

#[test]
fn link_succeeds_on_nonexistent_target_if_ignoring_missing_target() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  let settings = initialize_settings_object(&[(
    String::from(IGNORE_MISSING_TARGET_SETTING),
    Setting::Boolean(true),
  )]);
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target"),
    &settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  action.execute()
}

#[test]
fn link_fails_on_existing_link() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  fs.create_dir("/home/user/target2").unwrap();
  fs.symlink("/home/user/target", "/home/user/path").unwrap();
  let settings = Settings::new();
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target2"),
    &settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  check_action_fail(
        &action,
        format!(
            "Could create {} pointing to {}, this shouldn't happen since the {} already exists as a symlink to {}",
            action.path(),
            action.target(),
            action.path(),
            fs.get_symlink_src(action.path()).unwrap().to_str().unwrap()
        ),
    )
}

#[test]
fn link_succeeds_on_existing_link_with_relink() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  fs.create_dir("/home/user/target2").unwrap();
  fs.symlink("/home/user/target", "/home/user/path").unwrap();
  let settings =
    initialize_settings_object(&[(String::from(RELINK_SETTING), Setting::Boolean(true))]);
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target2"),
    &settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  action.execute()
}

#[test]
fn link_fails_on_existing_file_with_relink() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  fs.create_dir("/home/user/target2").unwrap();
  fs.create_file("/home/user/path", "").unwrap();
  let settings =
    initialize_settings_object(&[(String::from(RELINK_SETTING), Setting::Boolean(true))]);
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target2"),
    &settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  check_action_fail(
    &action,
    format!(
      "Could create {} pointing to {}, this shouldn't happen since the {} already exists as a file",
      action.path(),
      action.target(),
      action.path(),
    ),
  )
}

#[test]
fn link_fails_on_existing_dir_with_relink() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  fs.create_dir("/home/user/target2").unwrap();
  fs.create_dir("/home/user/path").unwrap();
  let settings =
    initialize_settings_object(&[(String::from(RELINK_SETTING), Setting::Boolean(true))]);
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target2"),
    &settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  check_action_fail(
    &action,
    format!(
      "Could create {} pointing to {}, this shouldn't happen since the {} already exists as a dir",
      action.path(),
      action.target(),
      action.path(),
    ),
  )
}

#[test]
fn link_succeeds_on_existing_link_with_force() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  fs.create_dir("/home/user/target2").unwrap();
  fs.symlink("/home/user/target", "/home/user/path").unwrap();
  let settings =
    initialize_settings_object(&[(String::from(FORCE_SETTING), Setting::Boolean(true))]);
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target2"),
    &settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  action.execute()
}

#[test]
fn link_fails_on_existing_file_with_force() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  fs.create_dir("/home/user/target2").unwrap();
  fs.create_file("/home/user/path", "").unwrap();
  let settings =
    initialize_settings_object(&[(String::from(FORCE_SETTING), Setting::Boolean(true))]);
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target2"),
    &settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  action.execute()
}

#[test]
fn link_fails_on_existing_dir_with_force() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  fs.create_dir("/home/user/target2").unwrap();
  fs.create_dir("/home/user/path").unwrap();
  let settings =
    initialize_settings_object(&[(String::from(FORCE_SETTING), Setting::Boolean(true))]);
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target2"),
    &settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  action.execute()
}

#[test]
fn link_resolves_symlink_target() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  fs.symlink("/home/user/target", "/home/user/symlink")
    .unwrap();
  let settings = initialize_settings_object(&[(
    RESOLVE_SYMLINK_TARGET_SETTING.to_string(),
    Setting::Boolean(true),
  )]);
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/symlink"),
    &settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  action.execute().unwrap();
  let source = fs.get_symlink_src("/home/user/path").unwrap();
  assert!(source == *"/home/user/target");
  Ok(())
}

#[test]
fn link_action_parsed_from_plain_link() -> Result<(), DotfilesError> {
  let fs = filesystem::FakeFileSystem::new();
  setup_fs(&fs)?;
  fs.create_file("/home/user/the_file", String::from("aaa").as_bytes())
    .unwrap();
  let default_settings = Settings::new();
  let yaml = read_test_yaml("directive/link/plain_link.yaml")
    .unwrap()
    .pop()
    .unwrap();

  let action = dotfiles_actions::link::action::parse_action::<filesystem::FakeFileSystem>(
    fs.clone(),
    &default_settings,
    &yaml,
    &PathBuf::from("/home/user"),
  )?;
  assert_eq!(action.path(), "a_link");
  assert_eq!(action.target(), "/home/user/the_file");

  action.execute()?;
  assert!(fs.is_file("a_link"));
  assert!(fs.is_file("/home/user/a_link"));
  Ok(())
}

#[test]
fn link_action_generates_script_variants() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();

  // Plain link (no force, no relink, check missing target)
  let plain = FakeLinkAction::new(
    fs.clone(),
    String::from("~/a_link"),
    String::from("the_file"),
    &Settings::new(),
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  assert_eq!(
    plain.generate_script()?,
    vec![
      "[ -e /home/user/the_file ] || { printf 'Target %s does not exist\\n' /home/user/the_file >&2; exit 1; }",
      "if [ -e \"$HOME\"/a_link ] || [ -L \"$HOME\"/a_link ]; then printf '%s already exists\\n' \"$HOME\"/a_link >&2; exit 1; fi",
      "ln -s /home/user/the_file \"$HOME\"/a_link",
    ]
  );

  // Force + create_parent_dirs + ignore_missing_target + resolve_symlink_target
  let full_settings = initialize_settings_object(&[
    (FORCE_SETTING.to_owned(), Setting::Boolean(true)),
    (
      CREATE_PARENT_DIRS_SETTING.to_owned(),
      Setting::Boolean(true),
    ),
    (
      IGNORE_MISSING_TARGET_SETTING.to_owned(),
      Setting::Boolean(true),
    ),
    (
      RESOLVE_SYMLINK_TARGET_SETTING.to_owned(),
      Setting::Boolean(true),
    ),
  ]);
  let full = FakeLinkAction::new(
    fs.clone(),
    String::from("~/sub/a_link"),
    String::from("/tmp/sym"),
    &full_settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  assert_eq!(
    full.generate_script()?,
    vec![
      "_target=\"$(resolve_symlink_target /tmp/sym)\"",
      "mkdir -p \"$HOME\"/sub",
      "rm -rf \"$HOME\"/sub/a_link",
      "ln -s \"$_target\" \"$HOME\"/sub/a_link",
    ]
  );

  // Relink only
  let relink_settings = initialize_settings_object(&[
    (RELINK_SETTING.to_owned(), Setting::Boolean(true)),
    (
      IGNORE_MISSING_TARGET_SETTING.to_owned(),
      Setting::Boolean(true),
    ),
  ]);
  let relink = FakeLinkAction::new(
    fs,
    String::from("/tmp/link"),
    String::from("/tmp/target"),
    &relink_settings,
    &default_settings(),
    PathBuf::from("/home/user"),
  )?;
  assert_eq!(
    relink.generate_script()?,
    vec![
      "if [ -L /tmp/link ]; then rm -f /tmp/link; elif [ -e /tmp/link ]; then printf '%s already exists\\n' /tmp/link >&2; exit 1; fi",
      "ln -s /tmp/target /tmp/link",
    ]
  );
  Ok(())
}
