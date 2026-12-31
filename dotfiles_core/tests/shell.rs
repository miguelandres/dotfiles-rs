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
#[cfg(unix)]
use std::process::Command;

use dotfiles_core::path::{normalize_path, relative_path};
use dotfiles_core::shell::{
  ci_check_shell_function, log_file_shell_function, log_step_shell_function,
  resolve_symlink_target_shell_function, shell_cd_command, shell_escape,
  shell_escape_relative_parent_path, shell_escape_relative_path,
  shell_escape_runtime_absolute_path,
};

#[test]
fn shell_escape_handles_safe_and_special_strings() {
  assert_eq!(shell_escape(""), "''");
  assert_eq!(shell_escape("/usr/local/bin/brew"), "/usr/local/bin/brew");
  assert_eq!(
    shell_escape("foo-bar_1.2:3@4+5,6=7"),
    "foo-bar_1.2:3@4+5,6=7"
  );
  assert_eq!(shell_escape("hello world"), "'hello world'");
  assert_eq!(shell_escape("it's a test"), "'it'\\''s a test'");
  assert_eq!(shell_escape("$HOME; rm -rf /"), "'$HOME; rm -rf /'");
}

#[test]
fn shell_escape_relative_path_preserves_tilde_and_relative() {
  assert_eq!(shell_escape_relative_path("~"), "\"$HOME\"");
  assert_eq!(shell_escape_relative_path("~/"), "\"$HOME\"");
  assert_eq!(
    shell_escape_relative_path("~/src/dotfiles"),
    "\"$HOME\"/src/dotfiles"
  );
  assert_eq!(
    shell_escape_relative_path("~/My Files/it's"),
    "\"$HOME\"/'My Files/it'\\''s'"
  );
  assert_eq!(shell_escape_relative_path("/abs/path"), "/abs/path");
  assert_eq!(shell_escape_relative_path("sub/dir"), "sub/dir");
  assert_eq!(shell_escape_relative_path("my dir/file"), "'my dir/file'");
}

#[test]
fn shell_escape_runtime_absolute_path_uses_pwd_and_home() {
  assert_eq!(shell_escape_runtime_absolute_path("~"), "\"$HOME\"");
  assert_eq!(shell_escape_runtime_absolute_path("~/"), "\"$HOME\"");
  assert_eq!(
    shell_escape_runtime_absolute_path("~/src/dotfiles"),
    "\"$HOME\"/src/dotfiles"
  );
  assert_eq!(shell_escape_runtime_absolute_path("."), "\"$PWD\"");
  assert_eq!(shell_escape_runtime_absolute_path("./"), "\"$PWD\"");
  assert_eq!(
    shell_escape_runtime_absolute_path("./sub/file"),
    "\"$PWD\"/sub/file"
  );
  assert_eq!(
    shell_escape_runtime_absolute_path("sub/my file"),
    "\"$PWD\"/'sub/my file'"
  );
  assert_eq!(
    shell_escape_runtime_absolute_path("../other/file"),
    "\"$PWD\"/../other/file"
  );
  assert_eq!(shell_escape_runtime_absolute_path("/abs/path"), "/abs/path");
}

#[test]
fn shell_escape_relative_parent_path_handles_all_cases() {
  assert_eq!(shell_escape_relative_parent_path("~"), None);
  assert_eq!(
    shell_escape_relative_parent_path("~/a"),
    Some("\"$HOME\"".to_owned())
  );
  assert_eq!(
    shell_escape_relative_parent_path("~/a/b/c"),
    Some("\"$HOME\"/a/b".to_owned())
  );
  assert_eq!(shell_escape_relative_parent_path("file"), None);
  assert_eq!(shell_escape_relative_parent_path("./file"), None);
  assert_eq!(
    shell_escape_relative_parent_path("sub/file"),
    Some("sub".to_owned())
  );
  assert_eq!(
    shell_escape_relative_parent_path("../sub/file"),
    Some("../sub".to_owned())
  );
  assert_eq!(
    shell_escape_relative_parent_path("/tmp/sub/file"),
    Some("/tmp/sub".to_owned())
  );
  assert_eq!(shell_escape_relative_parent_path("/"), None);
}

#[test]
fn normalize_and_relative_path_navigate_up_down_and_sideways() {
  assert_eq!(
    normalize_path(Path::new("/a/b/../c/./d")),
    PathBuf::from("/a/c/d")
  );
  assert_eq!(normalize_path(Path::new(".")), PathBuf::from("."));

  assert_eq!(
    relative_path(Path::new("/repo/tests"), Path::new("/repo/tests")),
    Some(PathBuf::from("."))
  );
  assert_eq!(
    relative_path(Path::new("/repo"), Path::new("/repo/tests")),
    Some(PathBuf::from("tests"))
  );
  assert_eq!(
    relative_path(
      Path::new("/repo/configs/zsh"),
      Path::new("/repo/configs/git")
    ),
    Some(PathBuf::from("../git"))
  );
  assert_eq!(
    relative_path(Path::new("/repo/a/b/c"), Path::new("/repo")),
    Some(PathBuf::from("../../.."))
  );
  assert_eq!(
    relative_path(Path::new("/repo/a/b/c"), Path::new("/repo/x/y")),
    Some(PathBuf::from("../../../x/y"))
  );
  assert_eq!(
    relative_path(Path::new("/repo/tests"), Path::new("relative")),
    None
  );
}

#[test]
fn shell_cd_command_handles_leading_dash() {
  assert_eq!(shell_cd_command("sub/dir"), "cd sub/dir");
  assert_eq!(shell_cd_command("../other"), "cd ../other");
  assert_eq!(shell_cd_command("my dir"), "cd 'my dir'");
  assert_eq!(shell_cd_command("-weird"), "cd -- -weird");
}

#[cfg(unix)]
#[test]
fn resolve_symlink_target_shell_function_fails_on_symlink_loop() {
  use std::os::unix::fs::symlink;

  let tmp = tempfile::tempdir().unwrap();
  let loop_a = tmp.path().join("loop_a");
  let loop_b = tmp.path().join("loop_b");
  symlink(&loop_b, &loop_a).unwrap();
  symlink(&loop_a, &loop_b).unwrap();

  let script = format!(
    "#!/bin/zsh\nset -eu\n{}\n_target=\"$(resolve_symlink_target {})\"\n",
    resolve_symlink_target_shell_function(),
    shell_escape(loop_a.to_str().unwrap())
  );
  let output = Command::new("zsh")
    .arg("-c")
    .arg(&script)
    .output()
    .expect("failed to run zsh");

  assert!(!output.status.success(), "expected symlink loop to fail");
  let stderr = String::from_utf8_lossy(&output.stderr);
  assert!(
    stderr.contains("Too many levels of symbolic links"),
    "unexpected stderr: {stderr}"
  );
}

#[cfg(unix)]
#[test]
fn helper_shell_functions_are_valid_zsh() {
  let script = format!(
    "#!/bin/zsh\nset -eu\n{}\n{}\n{}\n{}\n",
    log_file_shell_function(),
    log_step_shell_function(),
    ci_check_shell_function(),
    resolve_symlink_target_shell_function()
  );
  let output = Command::new("zsh")
    .arg("-n")
    .arg("-c")
    .arg(&script)
    .output()
    .expect("failed to run zsh -n");
  assert!(
    output.status.success(),
    "zsh -n failed: {}",
    String::from_utf8_lossy(&output.stderr)
  );
}

#[cfg(unix)]
#[test]
fn log_helper_functions_format_plain_and_colored_output() {
  let script = format!(
    "#!/bin/zsh\nset -eu\n{}\n{}\nlog_file 'sub/config.yaml'\nlog_step 'Creating directory foo'\n",
    log_file_shell_function(),
    log_step_shell_function()
  );

  let plain = Command::new("zsh")
    .arg("-c")
    .arg(&script)
    .env_remove("FORCE_COLOR")
    .env_remove("NO_COLOR")
    .output()
    .expect("failed to run zsh");
  assert!(plain.status.success());
  assert_eq!(
    String::from_utf8_lossy(&plain.stdout),
    "#### Entering file sub/config.yaml\n==== Creating directory foo ====\n"
  );

  let colored = Command::new("zsh")
    .arg("-c")
    .arg(&script)
    .env("FORCE_COLOR", "1")
    .env_remove("NO_COLOR")
    .output()
    .expect("failed to run zsh");
  assert!(colored.status.success());
  assert_eq!(
    String::from_utf8_lossy(&colored.stdout),
    "\x1b[33m#### Entering file sub/config.yaml\x1b[0m\n\x1b[32m====\x1b[0m Creating directory foo \x1b[32m====\x1b[0m\n"
  );

  let no_color = Command::new("zsh")
    .arg("-c")
    .arg(&script)
    .env("FORCE_COLOR", "1")
    .env("NO_COLOR", "1")
    .output()
    .expect("failed to run zsh");
  assert!(no_color.status.success());
  assert_eq!(
    String::from_utf8_lossy(&no_color.stdout),
    "#### Entering file sub/config.yaml\n==== Creating directory foo ====\n"
  );
}
