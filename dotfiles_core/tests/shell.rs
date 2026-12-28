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

use std::path::Path;

use dotfiles_core::error::DotfilesError;
use dotfiles_core::shell::{
  ci_check_shell_function, resolve_symlink_target_shell_function, shell_escape,
  shell_escape_parent_path, shell_escape_path,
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
fn shell_escape_path_preserves_tilde_and_resolves_relative() -> Result<(), DotfilesError> {
  let current_dir = Path::new("/repo/config");
  assert_eq!(shell_escape_path("~", current_dir)?, "\"$HOME\"");
  assert_eq!(shell_escape_path("~/", current_dir)?, "\"$HOME\"");
  assert_eq!(
    shell_escape_path("~/src/dotfiles", current_dir)?,
    "\"$HOME\"/src/dotfiles"
  );
  assert_eq!(
    shell_escape_path("~/My Files/it's", current_dir)?,
    "\"$HOME\"/'My Files/it'\\''s'"
  );
  assert_eq!(shell_escape_path("/abs/path", current_dir)?, "/abs/path");
  assert_eq!(
    shell_escape_path("sub/dir", current_dir)?,
    "/repo/config/sub/dir"
  );
  Ok(())
}

#[test]
fn shell_escape_parent_path_handles_tilde_relative_and_absolute() -> Result<(), DotfilesError> {
  let current_dir = Path::new("/repo/config");
  assert_eq!(shell_escape_parent_path("~", current_dir)?, None);
  assert_eq!(
    shell_escape_parent_path("~/a", current_dir)?,
    Some("\"$HOME\"".to_owned())
  );
  assert_eq!(
    shell_escape_parent_path("~/a/b/c", current_dir)?,
    Some("\"$HOME\"/a/b".to_owned())
  );
  assert_eq!(
    shell_escape_parent_path("file", current_dir)?,
    Some("/repo/config".to_owned())
  );
  assert_eq!(
    shell_escape_parent_path("sub/file", current_dir)?,
    Some("/repo/config/sub".to_owned())
  );
  assert_eq!(
    shell_escape_parent_path("/tmp/sub/file", current_dir)?,
    Some("/tmp/sub".to_owned())
  );
  assert_eq!(shell_escape_parent_path("/", current_dir)?, None);
  Ok(())
}

#[cfg(unix)]
#[test]
fn helper_shell_functions_are_valid_posix_sh() {
  use std::process::Command;

  let script = format!(
    "#!/bin/sh\nset -eu\n{}\n{}\n",
    ci_check_shell_function(),
    resolve_symlink_target_shell_function()
  );
  let output = Command::new("/bin/sh")
    .arg("-n")
    .arg("-c")
    .arg(&script)
    .output()
    .expect("failed to run /bin/sh -n");
  assert!(
    output.status.success(),
    "sh -n failed: {}",
    String::from_utf8_lossy(&output.stderr)
  );
}
