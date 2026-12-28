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

use std::convert::TryFrom;
use std::fs;
use std::path::PathBuf;
use std::process::Command as StdCommand;
use std::time::{SystemTime, UNIX_EPOCH};

use dotfiles_core::error::DotfilesError;
use dotfiles_processor::context::Context;
use dotfiles_processor::flags::{Command, FlagData, LogLevelFilter};
use dotfiles_processor::process::process;

fn unique_temp_dir(prefix: &str) -> PathBuf {
  let nanos = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap()
    .as_nanos();
  let dir = std::env::temp_dir().join(format!("{}_{}_{}", prefix, std::process::id(), nanos));
  fs::create_dir_all(&dir).unwrap();
  dir
}

#[cfg(unix)]
#[test]
fn generate_script_end_to_end_executes_and_respects_ci() -> Result<(), DotfilesError> {
  let tmp = unique_temp_dir("dotfiles_gen_script");
  let sub_yaml = tmp.join("sub.yaml");
  let main_yaml = tmp.join("main.yaml");
  let target_file = tmp.join("real_target.txt");
  let intermediate_link = tmp.join("intermediate_link");
  let output_script = tmp.join("setup.sh");

  fs::write(&target_file, "hello").unwrap();
  std::os::unix::fs::symlink(&target_file, &intermediate_link).unwrap();

  fs::write(
    &sub_yaml,
    "\
steps:
  - create:
      - dir: sub_dir
        create_parent_dirs: true
  - exec:
      - cmd: touch ci_skipped_marker
        skip_in_ci: true
      - cmd: touch always_marker
",
  )
  .unwrap();

  fs::write(
    &main_yaml,
    format!(
      "\
defaults:
  create:
    create_parent_dirs: true
  link:
    create_parent_dirs: true
    force: true
steps:
  - create:
      - dir: plain_dir
        create_parent_dirs: false
      - nested/dir
  - link:
      - path: nested/dir/resolved_link
        target: {}
        resolve_symlink_target: true
  - subconfig:
      - sub.yaml
",
      intermediate_link.display()
    ),
  )
  .unwrap();

  let flag_data = FlagData {
    command: Command::GenerateScript {
      file: main_yaml.to_str().unwrap().to_owned(),
      output: Some(output_script.to_str().unwrap().to_owned()),
    },
    log_level_filter: LogLevelFilter::Info,
  };
  process(&flag_data)?;

  let script = fs::read_to_string(&output_script).unwrap();
  assert!(script.starts_with("#!/bin/sh\n"));
  assert!(script.contains("set -eu\n"));
  assert!(script.contains("is_running_in_ci()"));
  assert!(script.contains("resolve_symlink_target()"));
  assert!(script.contains("# Subconfig:"));

  // Verify POSIX syntax check passes
  let syntax_check = StdCommand::new("/bin/sh")
    .arg("-n")
    .arg(&output_script)
    .output()
    .unwrap();
  assert!(
    syntax_check.status.success(),
    "sh -n failed: {}",
    String::from_utf8_lossy(&syntax_check.stderr)
  );

  // Execute script with CI=1: ci_skipped_marker should NOT be created
  let ci_run = StdCommand::new("/bin/sh")
    .arg(&output_script)
    .env("CI", "1")
    .output()
    .unwrap();
  assert!(
    ci_run.status.success(),
    "script failed in CI mode: {}",
    String::from_utf8_lossy(&ci_run.stderr)
  );
  assert!(tmp.join("plain_dir").is_dir());
  assert!(tmp.join("nested/dir").is_dir());
  assert!(tmp.join("sub_dir").is_dir());
  assert!(tmp.join("always_marker").is_file());
  assert!(!tmp.join("ci_skipped_marker").exists());
  assert_eq!(
    fs::read_link(tmp.join("nested/dir/resolved_link")).unwrap(),
    target_file
  );

  // Execute script without CI env vars: ci_skipped_marker SHOULD be created
  let mut non_ci_cmd = StdCommand::new("/bin/sh");
  non_ci_cmd.arg(&output_script);
  for var in dotfiles_core::action::CI_ENV_VARS {
    non_ci_cmd.env_remove(var);
  }
  let non_ci_run = non_ci_cmd.output().unwrap();
  assert!(
    non_ci_run.status.success(),
    "script failed in non-CI mode: {}",
    String::from_utf8_lossy(&non_ci_run.stderr)
  );
  assert!(tmp.join("ci_skipped_marker").is_file());

  fs::remove_dir_all(&tmp).unwrap();
  Ok(())
}

#[test]
fn generate_script_omits_unused_helpers() -> Result<(), DotfilesError> {
  let tmp = unique_temp_dir("dotfiles_gen_minimal");
  let yaml_path = tmp.join("minimal.yaml");
  fs::write(
    &yaml_path,
    "\
steps:
  - create:
      - some_dir
",
  )
  .unwrap();

  let mut ctx = Context::try_from(yaml_path.as_path())?;
  ctx.parse_file()?;
  let script = ctx.generate_script()?;

  assert!(script.starts_with("#!/bin/sh\n"));
  assert!(script.contains("set -eu\n"));
  assert!(!script.contains("is_running_in_ci()"));
  assert!(!script.contains("resolve_symlink_target()"));
  assert!(script.contains("mkdir"));

  fs::remove_dir_all(&tmp).unwrap();
  Ok(())
}
