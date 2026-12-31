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

#![cfg(unix)]

use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use dotfiles_core::path::{find_executable_in_path, is_executable_file, process_home_dir_in_path};

static PATH_LOCK: Mutex<()> = Mutex::new(());

#[test]
fn test_converts_tilde_to_absolute() {
  let path = PathBuf::from("~");
  assert!(path.is_relative());
  assert!(!path.is_absolute());
  let new_path = process_home_dir_in_path(&path);
  assert!(new_path.is_absolute());
  assert!(!new_path.is_relative());
  assert_ne!(&path, &new_path);

  let path = PathBuf::from("~/my_file");
  assert!(path.is_relative());
  assert!(!path.is_absolute());
  let new_path = process_home_dir_in_path(&path);
  assert!(new_path.is_absolute());
  assert!(!new_path.is_relative());
  assert_ne!(&path, &new_path);
  assert!(new_path.ends_with("my_file"));
}

#[test]
fn test_does_not_convert_component_that_starts_with_tilde() {
  let path = PathBuf::from("~arg/some");
  assert!(path.is_relative());
  assert!(!path.is_absolute());
  let new_path = process_home_dir_in_path(&path);
  // no change should have happened
  assert!(new_path.is_relative());
  assert!(!new_path.is_absolute());
  assert_eq!(&path, &new_path);
}

#[test]
fn is_executable_file_distinguishes_executables_plain_files_and_dirs() {
  let nanos = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap()
    .as_nanos();
  let tmp = env::temp_dir().join(format!(
    "dotfiles_path_exec_{}_{}",
    std::process::id(),
    nanos
  ));
  fs::create_dir_all(&tmp).unwrap();

  let exec_file = tmp.join("run.sh");
  fs::write(&exec_file, "#!/bin/sh\n").unwrap();
  fs::set_permissions(&exec_file, fs::Permissions::from_mode(0o755)).unwrap();

  let non_exec_file = tmp.join("readme.txt");
  fs::write(&non_exec_file, "hello").unwrap();
  fs::set_permissions(&non_exec_file, fs::Permissions::from_mode(0o644)).unwrap();

  let sub_dir = tmp.join("sub");
  fs::create_dir(&sub_dir).unwrap();

  assert!(is_executable_file(&exec_file));
  assert!(!is_executable_file(&non_exec_file));
  assert!(!is_executable_file(&sub_dir));
  assert!(!is_executable_file(&tmp.join("missing")));

  fs::remove_dir_all(&tmp).unwrap();
}

#[test]
fn find_executable_in_path_respects_order_and_skips_non_executables() {
  let _lock = PATH_LOCK.lock().unwrap();
  let nanos = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap()
    .as_nanos();
  let tmp = env::temp_dir().join(format!(
    "dotfiles_find_exec_{}_{}",
    std::process::id(),
    nanos
  ));
  let first_dir = tmp.join("first");
  let second_dir = tmp.join("second");
  fs::create_dir_all(&first_dir).unwrap();
  fs::create_dir_all(&second_dir).unwrap();

  // Non-executable file in first_dir must be skipped in favor of executable in second_dir
  let non_exec = first_dir.join("my_tool");
  fs::write(&non_exec, "not executable").unwrap();
  fs::set_permissions(&non_exec, fs::Permissions::from_mode(0o644)).unwrap();

  let real_exec = second_dir.join("my_tool");
  fs::write(&real_exec, "#!/bin/sh\n").unwrap();
  fs::set_permissions(&real_exec, fs::Permissions::from_mode(0o755)).unwrap();

  let prev_path = env::var_os("PATH");
  let joined_path = env::join_paths([&first_dir, &second_dir]).unwrap();
  // SAFETY: Synchronized by PATH_LOCK within this test binary.
  unsafe {
    env::set_var("PATH", &joined_path);
  }

  let found = find_executable_in_path("my_tool");
  let missing = find_executable_in_path("definitely_missing_tool_xyz");

  // SAFETY: Synchronized by PATH_LOCK within this test binary.
  unsafe {
    match prev_path {
      Some(val) => env::set_var("PATH", val),
      None => env::remove_var("PATH"),
    }
  }
  fs::remove_dir_all(&tmp).unwrap();

  assert_eq!(found, Some(real_exec));
  assert_eq!(missing, None);
}
