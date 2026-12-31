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

use crate::utils::{EnvGuard, check_action_fail, read_test_yaml, setup_fs};
use dotfiles_actions::link::{FakeLinkAction, LinkDefaults};
use dotfiles_core::Action;
use dotfiles_core::error::DotfilesError;
use filesystem::FakeFileSystem;
use filesystem::FileSystem;
use filesystem::UnixFileSystem;
use strict_yaml_rust::StrictYamlLoader;

use std::path::PathBuf;

#[test]
fn skip_in_ci_is_respected() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  fs.create_dir("/home/user/target").unwrap();
  let options = LinkDefaults {
    skip_in_ci: true,
    ..Default::default()
  };
  let mut env = EnvGuard::lock();
  env.set("DOTFILES_TESTING_ENV_VAR", "true");
  env.set("TESTING_ONLY_FAKE_CI", "true");
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target"),
    options,
    PathBuf::from("/home/user"),
  );
  action.check_conditions_and_execute()?;
  assert!(fs.get_symlink_src("/home/user/path").is_err());

  env.remove("TESTING_ONLY_FAKE_CI");
  action.check_conditions_and_execute()?;
  assert_eq!(
    PathBuf::from("/home/user/target"),
    fs.get_symlink_src("/home/user/path").unwrap()
  );
  Ok(())
}

#[test]
fn convert_to_absolute() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  fs.create_dir("/home/user/target").unwrap();

  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("target"),
    LinkDefaults::default(),
    PathBuf::from("/home/user"),
  );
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
  let mut env = EnvGuard::lock();
  env.set("HOME", "/home/user");
  fs.create_dir("/home/user/target").unwrap();

  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("~/path"),
    String::from("/home/user/target"),
    LinkDefaults::default(),
    PathBuf::from("/home/user"),
  );
  action.check_conditions_and_execute()?;
  assert_eq!(
    PathBuf::from("/home/user/target"),
    fs.get_symlink_src("/home/user/path").unwrap()
  );
  Ok(())
}

#[test]
fn link_fails_on_nonexistent_path() {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/nonexistent_path/path"),
    String::from("/home/user/target"),
    LinkDefaults::default(),
    PathBuf::from("/home/user"),
  );
  check_action_fail(
    &action,
    format!(
      "Could create {} pointing to {}, this shouldn't happen since the path doesn't exist",
      action.path(),
      action.target()
    ),
  );
}

#[test]
fn link_succeeds_on_nonexistent_path_with_create_parent_dirs() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  let options = LinkDefaults {
    create_parent_dirs: true,
    ..Default::default()
  };
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/nonexistent_path/path"),
    String::from("/home/user/target"),
    options,
    PathBuf::from("/home/user"),
  );
  action.execute()
}

#[test]
fn link_fails_on_readonly_dir() {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/readonly").unwrap();
  fs.set_readonly("/home/user/readonly", true).unwrap();
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/readonly/some"),
    String::from("/home/user"),
    LinkDefaults::default(),
    PathBuf::from("/home/user"),
  );
  check_action_fail(
    &action,
    format!(
      "Could create {}, this shouldn't happen since it's in a readonly dir",
      action.path(),
    ),
  );
}

#[test]
fn link_fails_on_nonexistent_target() {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target"),
    LinkDefaults::default(),
    PathBuf::from("/home/user"),
  );
  check_action_fail(
    &action,
    format!(
      "Could create {} pointing to {}, this shouldn't happen since the target doesn't exist",
      action.path(),
      action.target()
    ),
  );
}

#[test]
fn link_succeeds_on_nonexistent_target_if_ignoring_missing_target() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  let options = LinkDefaults {
    ignore_missing_target: true,
    ..Default::default()
  };
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target"),
    options,
    PathBuf::from("/home/user"),
  );
  action.execute()?;
  assert_eq!(
    PathBuf::from("/home/user/target"),
    fs.get_symlink_src("/home/user/path").unwrap()
  );
  Ok(())
}

#[test]
fn link_fails_on_existing_link() {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  fs.create_dir("/home/user/target2").unwrap();
  fs.symlink("/home/user/target", "/home/user/path").unwrap();
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target2"),
    LinkDefaults::default(),
    PathBuf::from("/home/user"),
  );
  check_action_fail(
    &action,
    format!(
      "Could create {} pointing to {}, this shouldn't happen since the {} already exists as a symlink to {}",
      action.path(),
      action.target(),
      action.path(),
      fs.get_symlink_src(action.path()).unwrap().to_str().unwrap()
    ),
  );
}

#[test]
fn link_succeeds_on_existing_link_with_relink() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  fs.create_dir("/home/user/target2").unwrap();
  fs.symlink("/home/user/target", "/home/user/path").unwrap();
  let options = LinkDefaults {
    relink: true,
    ..Default::default()
  };
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target2"),
    options,
    PathBuf::from("/home/user"),
  );
  action.execute()
}

#[test]
fn link_fails_on_existing_file_with_relink() {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  fs.create_dir("/home/user/target2").unwrap();
  fs.create_file("/home/user/path", "").unwrap();
  let options = LinkDefaults {
    relink: true,
    ..Default::default()
  };
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target2"),
    options,
    PathBuf::from("/home/user"),
  );
  check_action_fail(
    &action,
    format!(
      "Could create {} pointing to {}, this shouldn't happen since the {} already exists as a file",
      action.path(),
      action.target(),
      action.path(),
    ),
  );
}

#[test]
fn link_fails_on_existing_dir_with_relink() {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  fs.create_dir("/home/user/target2").unwrap();
  fs.create_dir("/home/user/path").unwrap();
  let options = LinkDefaults {
    relink: true,
    ..Default::default()
  };
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target2"),
    options,
    PathBuf::from("/home/user"),
  );
  check_action_fail(
    &action,
    format!(
      "Could create {} pointing to {}, this shouldn't happen since the {} already exists as a dir",
      action.path(),
      action.target(),
      action.path(),
    ),
  );
}

#[test]
fn link_succeeds_on_existing_link_with_force() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  fs.create_dir("/home/user/target2").unwrap();
  fs.symlink("/home/user/target", "/home/user/path").unwrap();
  let options = LinkDefaults {
    force: true,
    ..Default::default()
  };
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target2"),
    options,
    PathBuf::from("/home/user"),
  );
  action.execute()
}

#[test]
fn link_succeeds_on_existing_file_with_force() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  fs.create_dir("/home/user/target2").unwrap();
  fs.create_file("/home/user/path", "").unwrap();
  let options = LinkDefaults {
    force: true,
    ..Default::default()
  };
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target2"),
    options,
    PathBuf::from("/home/user"),
  );
  action.execute()
}

#[test]
fn link_succeeds_on_existing_dir_with_force() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  fs.create_dir("/home/user/target2").unwrap();
  fs.create_dir("/home/user/path").unwrap();
  let options = LinkDefaults {
    force: true,
    ..Default::default()
  };
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/target2"),
    options,
    PathBuf::from("/home/user"),
  );
  action.execute()
}

#[test]
fn link_resolves_symlink_target() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs).expect("Failure setting up FakeFileSystem");
  fs.create_dir("/home/user/target").unwrap();
  fs.symlink("/home/user/target", "/home/user/symlink")
    .unwrap();
  let options = LinkDefaults {
    resolve_symlink_target: true,
    ..Default::default()
  };
  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/path"),
    String::from("/home/user/symlink"),
    options,
    PathBuf::from("/home/user"),
  );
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
  let default_settings = LinkDefaults::default();
  let yaml = read_test_yaml("actions/link/plain_link.yaml")
    .unwrap()
    .pop()
    .unwrap();

  let action = dotfiles_actions::link::parse_action::<filesystem::FakeFileSystem>(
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
fn link_action_rejects_invalid_boolean_option_instead_of_falling_back() {
  let fs = FakeFileSystem::new();
  let docs = StrictYamlLoader::load_from_str(
    "\
path: ~/a_link
target: the_file
force: not_a_bool
",
  )
  .unwrap();
  let err = dotfiles_actions::link::parse_action(
    fs,
    &LinkDefaults::default(),
    &docs[0],
    &PathBuf::from("/home/user"),
  )
  .unwrap_err();
  assert!(err.is_wrong_yaml());
}

#[test]
fn link_action_rejects_unknown_keys() {
  let fs = FakeFileSystem::new();
  let docs = StrictYamlLoader::load_from_str(
    "\
path: ~/a_link
target: the_file
unknown_opt: true
",
  )
  .unwrap();
  let err = dotfiles_actions::link::parse_action(
    fs,
    &LinkDefaults::default(),
    &docs[0],
    &PathBuf::from("/home/user"),
  )
  .unwrap_err();
  assert!(err.is_inconsistent_config(), "unexpected error: {err}");
  assert!(err.message().contains("unknown_opt"));
}

#[test]
fn link_action_generates_script_variants() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();

  // Plain link (no force, no relink, check missing target)
  let plain = FakeLinkAction::new(
    fs.clone(),
    String::from("~/a_link"),
    String::from("the_file"),
    LinkDefaults::default(),
    PathBuf::from("/home/user"),
  );
  assert_eq!(
    plain.generate_script()?,
    vec![
      "[ -e \"$PWD\"/the_file ] || { printf 'Target %s does not exist\\n' \"$PWD\"/the_file >&2; exit 1; }",
      &[
        "if [ ! -L \"$HOME\"/a_link ] || [ \"$(readlink -- \"$HOME\"/a_link)\" != \"$PWD\"/the_file ]; then",
        "  if [ -e \"$HOME\"/a_link ] || [ -L \"$HOME\"/a_link ]; then printf '%s already exists\\n' \"$HOME\"/a_link >&2; exit 1; fi",
        "  log_step 'Creating symlink ~/a_link -> the_file'",
        "  ln -s -- \"$PWD\"/the_file \"$HOME\"/a_link",
        "fi",
      ]
      .join("\n"),
    ]
  );

  // Force + create_parent_dirs + ignore_missing_target + resolve_symlink_target
  let full_options = LinkDefaults {
    force: true,
    create_parent_dirs: true,
    ignore_missing_target: true,
    resolve_symlink_target: true,
    ..Default::default()
  };
  let full = FakeLinkAction::new(
    fs.clone(),
    String::from("~/sub/a_link"),
    String::from("/tmp/sym"),
    full_options,
    PathBuf::from("/home/user"),
  );
  assert_eq!(
    full.generate_script()?,
    vec![
      "_target=\"$(resolve_symlink_target /tmp/sym)\"",
      &[
        "if [ ! -L \"$HOME\"/sub/a_link ] || [ \"$(readlink -- \"$HOME\"/sub/a_link)\" != \"$_target\" ]; then",
        "  mkdir -p -- \"$HOME\"/sub",
        "  rm -rf -- \"$HOME\"/sub/a_link",
        "  log_step 'Creating symlink ~/sub/a_link -> /tmp/sym'",
        "  ln -s -- \"$_target\" \"$HOME\"/sub/a_link",
        "fi",
      ]
      .join("\n"),
    ]
  );

  // Relink only
  let relink_options = LinkDefaults {
    relink: true,
    ignore_missing_target: true,
    ..Default::default()
  };
  let relink = FakeLinkAction::new(
    fs,
    String::from("/tmp/link"),
    String::from("/tmp/target"),
    relink_options,
    PathBuf::from("/home/user"),
  );
  assert_eq!(
    relink.generate_script()?,
    vec![
      [
        "if [ ! -L /tmp/link ] || [ \"$(readlink -- /tmp/link)\" != /tmp/target ]; then",
        "  if [ -L /tmp/link ]; then rm -f -- /tmp/link; elif [ -e /tmp/link ]; then printf '%s already exists\\n' /tmp/link >&2; exit 1; fi",
        "  log_step 'Creating symlink /tmp/link -> /tmp/target'",
        "  ln -s -- /tmp/target /tmp/link",
        "fi",
      ]
      .join("\n")
    ]
  );
  Ok(())
}

#[test]
fn link_is_idempotent_across_modes() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  fs.create_file("/home/user/the_file", "content").unwrap();
  fs.create_dir("/home/user/the_dir").unwrap();

  // Plain link (force: false, relink: false) run twice
  let plain = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/plain_link"),
    String::from("/home/user/the_file"),
    LinkDefaults::default(),
    PathBuf::from("/home/user"),
  );
  plain.execute()?;
  plain.execute()?;
  assert_eq!(
    fs.get_symlink_src("/home/user/plain_link").unwrap(),
    PathBuf::from("/home/user/the_file")
  );

  // Relink mode run twice
  let relink = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/relink_link"),
    String::from("/home/user/the_file"),
    LinkDefaults {
      relink: true,
      ..Default::default()
    },
    PathBuf::from("/home/user"),
  );
  relink.execute()?;
  relink.execute()?;
  assert_eq!(
    fs.get_symlink_src("/home/user/relink_link").unwrap(),
    PathBuf::from("/home/user/the_file")
  );

  // Force mode linking to a directory run twice
  let force_dir = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/dir_link"),
    String::from("/home/user/the_dir"),
    LinkDefaults {
      force: true,
      ..Default::default()
    },
    PathBuf::from("/home/user"),
  );
  force_dir.execute()?;
  force_dir.execute()?;
  assert_eq!(
    fs.get_symlink_src("/home/user/dir_link").unwrap(),
    PathBuf::from("/home/user/the_dir")
  );
  assert!(fs.is_dir("/home/user/the_dir"));
  Ok(())
}

#[test]
fn link_handles_broken_symlinks_idempotently() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;

  // Dangling symlink created with ignore_missing_target: true, then executed again
  let missing_plain = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/dangling"),
    String::from("/home/user/does_not_exist"),
    LinkDefaults {
      ignore_missing_target: true,
      ..Default::default()
    },
    PathBuf::from("/home/user"),
  );
  missing_plain.execute()?;
  missing_plain.execute()?;
  assert_eq!(
    fs.get_symlink_src("/home/user/dangling").unwrap(),
    PathBuf::from("/home/user/does_not_exist")
  );

  // Dangling symlink pointing elsewhere fails without force/relink
  let conflict = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/dangling"),
    String::from("/home/user/other_missing"),
    LinkDefaults {
      ignore_missing_target: true,
      ..Default::default()
    },
    PathBuf::from("/home/user"),
  );
  check_action_fail(
    &conflict,
    "Should fail when dangling symlink points elsewhere without force/relink".into(),
  );

  // Relink replaces dangling symlink pointing elsewhere
  let relink_dangling = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/dangling"),
    String::from("/home/user/other_missing"),
    LinkDefaults {
      relink: true,
      ignore_missing_target: true,
      ..Default::default()
    },
    PathBuf::from("/home/user"),
  );
  relink_dangling.execute()?;
  relink_dangling.execute()?;
  assert_eq!(
    fs.get_symlink_src("/home/user/dangling").unwrap(),
    PathBuf::from("/home/user/other_missing")
  );

  // Force replaces dangling symlink pointing elsewhere
  let force_dangling = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/dangling"),
    String::from("/home/user/forced_missing"),
    LinkDefaults {
      force: true,
      ignore_missing_target: true,
      ..Default::default()
    },
    PathBuf::from("/home/user"),
  );
  force_dangling.execute()?;
  assert_eq!(
    fs.get_symlink_src("/home/user/dangling").unwrap(),
    PathBuf::from("/home/user/forced_missing")
  );
  Ok(())
}

#[test]
fn link_force_replaces_symlink_to_dir_without_deleting_target_dir() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  fs.create_dir("/home/user/original_dir").unwrap();
  fs.create_file("/home/user/original_dir/keep.txt", "precious")
    .unwrap();
  fs.create_dir("/home/user/new_dir").unwrap();
  fs.symlink("/home/user/original_dir", "/home/user/dir_link")
    .unwrap();

  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/dir_link"),
    String::from("/home/user/new_dir"),
    LinkDefaults {
      force: true,
      ..Default::default()
    },
    PathBuf::from("/home/user"),
  );
  action.execute()?;
  assert_eq!(
    fs.get_symlink_src("/home/user/dir_link").unwrap(),
    PathBuf::from("/home/user/new_dir")
  );
  assert!(fs.is_dir("/home/user/original_dir"));
  assert!(fs.is_file("/home/user/original_dir/keep.txt"));
  Ok(())
}

#[test]
fn link_resolve_symlink_target_errors_on_symlink_loop() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  fs.symlink("/home/user/loop_b", "/home/user/loop_a")
    .unwrap();
  fs.symlink("/home/user/loop_a", "/home/user/loop_b")
    .unwrap();

  let action = FakeLinkAction::new(
    fs,
    String::from("/home/user/final_link"),
    String::from("/home/user/loop_a"),
    LinkDefaults {
      resolve_symlink_target: true,
      ..Default::default()
    },
    PathBuf::from("/home/user"),
  );
  let err = action.execute().unwrap_err();
  assert!(err.is_fs_error(), "unexpected error: {err}");
  assert!(err.message().contains("Too many levels of symbolic links"));
  Ok(())
}

#[test]
fn link_resolve_symlink_target_is_idempotent() -> Result<(), DotfilesError> {
  let fs = FakeFileSystem::new();
  setup_fs(&fs)?;
  fs.create_dir("/home/user/real_target").unwrap();
  fs.symlink("/home/user/real_target", "/home/user/mid_link")
    .unwrap();

  let action = FakeLinkAction::new(
    fs.clone(),
    String::from("/home/user/final_link"),
    String::from("/home/user/mid_link"),
    LinkDefaults {
      resolve_symlink_target: true,
      ..Default::default()
    },
    PathBuf::from("/home/user"),
  );
  action.execute()?;
  action.execute()?;
  assert_eq!(
    fs.get_symlink_src("/home/user/final_link").unwrap(),
    PathBuf::from("/home/user/real_target")
  );
  Ok(())
}

#[cfg(unix)]
#[test]
fn link_generated_script_is_idempotent_in_zsh() -> Result<(), DotfilesError> {
  use dotfiles_core::shell::resolve_symlink_target_shell_function;
  use std::fs as std_fs;
  use std::os::unix::fs::symlink as std_symlink;
  use std::process::Command;

  let tmp_dir = tempfile::tempdir().unwrap();
  let tmp = tmp_dir.path();
  std_fs::create_dir_all(tmp.join("dir with spaces")).unwrap();
  std_fs::write(tmp.join("dir with spaces/it's target.txt"), "hello").unwrap();
  std_fs::create_dir_all(tmp.join("target_dir")).unwrap();
  std_symlink("target_dir", tmp.join("mid_sym")).unwrap();

  let fs = FakeFileSystem::new();
  let actions = vec![
    FakeLinkAction::new(
      fs.clone(),
      String::from("plain_link"),
      String::from("dir with spaces/it's target.txt"),
      LinkDefaults::default(),
      tmp.to_path_buf(),
    ),
    FakeLinkAction::new(
      fs.clone(),
      String::from("sub/it's a link"),
      String::from("dir with spaces/it's target.txt"),
      LinkDefaults {
        create_parent_dirs: true,
        relink: true,
        ..Default::default()
      },
      tmp.to_path_buf(),
    ),
    FakeLinkAction::new(
      fs.clone(),
      String::from("dir_link"),
      String::from("target_dir"),
      LinkDefaults {
        force: true,
        ..Default::default()
      },
      tmp.to_path_buf(),
    ),
    FakeLinkAction::new(
      fs.clone(),
      String::from("dangling_link"),
      String::from("nonexistent_target"),
      LinkDefaults {
        ignore_missing_target: true,
        ..Default::default()
      },
      tmp.to_path_buf(),
    ),
    FakeLinkAction::new(
      fs,
      String::from("resolved_link"),
      String::from("mid_sym"),
      LinkDefaults {
        resolve_symlink_target: true,
        ..Default::default()
      },
      tmp.to_path_buf(),
    ),
  ];

  let mut lines = vec![
    "#!/bin/zsh".to_owned(),
    "set -eu".to_owned(),
    dotfiles_core::shell::log_step_shell_function(),
    resolve_symlink_target_shell_function(),
  ];
  for action in &actions {
    lines.extend(action.generate_script()?);
  }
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
      "link script failed on run {run}: {}",
      String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    if run == 1 {
      assert!(stdout.contains("Creating symlink plain_link -> dir with spaces/it's target.txt"));
      assert!(stdout.contains("Creating symlink dir_link -> target_dir"));
      assert!(stdout.contains("Creating symlink resolved_link -> mid_sym"));
    } else {
      assert!(
        stdout.is_empty(),
        "expected no output on run 2, got: {stdout}"
      );
    }
  }

  let canonical_tmp = std_fs::canonicalize(tmp).unwrap();
  assert_eq!(
    std_fs::canonicalize(std_fs::read_link(tmp.join("plain_link")).unwrap()).unwrap(),
    canonical_tmp.join("dir with spaces/it's target.txt")
  );
  assert_eq!(
    std_fs::canonicalize(std_fs::read_link(tmp.join("sub/it's a link")).unwrap()).unwrap(),
    canonical_tmp.join("dir with spaces/it's target.txt")
  );
  assert_eq!(
    std_fs::canonicalize(std_fs::read_link(tmp.join("dir_link")).unwrap()).unwrap(),
    canonical_tmp.join("target_dir")
  );
  assert_eq!(
    std_fs::canonicalize(std_fs::read_link(tmp.join("resolved_link")).unwrap()).unwrap(),
    canonical_tmp.join("target_dir")
  );
  assert!(
    std_fs::read_link(tmp.join("dangling_link"))
      .unwrap()
      .ends_with("nonexistent_target")
  );

  Ok(())
}

#[cfg(unix)]
#[test]
fn link_generated_script_handles_leading_dash_paths_in_zsh() -> Result<(), DotfilesError> {
  use std::fs as std_fs;
  use std::os::unix::fs::symlink as std_symlink;
  use std::process::Command;

  let tmp_dir = tempfile::tempdir().unwrap();
  let tmp = tmp_dir.path();
  std_fs::write(tmp.join("-target.txt"), "hello").unwrap();
  std_fs::write(tmp.join("-forced_link"), "old").unwrap();
  std_symlink("old_target", tmp.join("-relinked")).unwrap();

  let fs = FakeFileSystem::new();
  let actions = vec![
    FakeLinkAction::new(
      fs.clone(),
      String::from("-dir/-link"),
      String::from("-target.txt"),
      LinkDefaults {
        create_parent_dirs: true,
        ..Default::default()
      },
      tmp.to_path_buf(),
    ),
    FakeLinkAction::new(
      fs.clone(),
      String::from("-forced_link"),
      String::from("-target.txt"),
      LinkDefaults {
        force: true,
        ..Default::default()
      },
      tmp.to_path_buf(),
    ),
    FakeLinkAction::new(
      fs,
      String::from("-relinked"),
      String::from("-target.txt"),
      LinkDefaults {
        relink: true,
        ..Default::default()
      },
      tmp.to_path_buf(),
    ),
  ];

  let mut lines = vec![
    "#!/bin/zsh".to_owned(),
    "set -eu".to_owned(),
    dotfiles_core::shell::log_step_shell_function(),
  ];
  for action in &actions {
    lines.extend(action.generate_script()?);
  }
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
      "dash link script failed on run {run}: {}",
      String::from_utf8_lossy(&out.stderr)
    );
  }

  let canonical_tmp = std_fs::canonicalize(tmp).unwrap();
  for link_rel in ["-dir/-link", "-forced_link", "-relinked"] {
    assert_eq!(
      std_fs::canonicalize(std_fs::read_link(tmp.join(link_rel)).unwrap()).unwrap(),
      canonical_tmp.join("-target.txt")
    );
  }
  Ok(())
}
