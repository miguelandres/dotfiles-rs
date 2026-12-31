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

use dotfiles_core::error::{DotfilesError, ErrorType};
use dotfiles_processor::context::Context;
use dotfiles_processor::step::Step;
use std::{
  fs,
  path::PathBuf,
  str::FromStr,
  time::{SystemTime, UNIX_EPOCH},
};
use strict_yaml_rust::StrictYaml;

#[test]
fn context_fails_to_parse_nonexistent_file() -> Result<(), DotfilesError> {
  let mut ctx = Context::try_from(get_test_file("i/dont/exist.yaml").as_path())?;
  assert!(ctx.parse_file().unwrap_err().is_fs_error());
  Ok(())
}

#[test]
fn context_fails_to_parse_file_with_no_root_hash() -> Result<(), DotfilesError> {
  let mut ctx = Context::try_from(get_test_file("context/errors/no_root_hash.yaml").as_path())?;
  assert!(ctx.parse_file().unwrap_err().is_wrong_yaml());
  Ok(())
}

#[test]
fn context_fails_multiple_defaults_same_action() -> Result<(), DotfilesError> {
  let mut ctx = Context::try_from(
    get_test_file("context/errors/multiple_defaults_same_action.yaml").as_path(),
  )?;
  assert!(ctx.parse_file().unwrap_err().is_yaml_parse_error());
  Ok(())
}

#[test]
fn context_fails_multiple_defaults_same_key() -> Result<(), DotfilesError> {
  let mut ctx =
    Context::try_from(get_test_file("context/errors/multiple_defaults_same_key.yaml").as_path())?;
  assert!(ctx.parse_file().unwrap_err().is_yaml_parse_error());
  Ok(())
}

#[test]
fn context_parses_correct_defaults() -> Result<(), DotfilesError> {
  let mut ctx = Context::try_from(get_test_file("context/correct_defaults.yaml").as_path())?;
  ctx.parse_file()?;
  assert!(ctx.defaults().create.create_parent_dirs);
  assert!(ctx.defaults().link.relink);
  assert!(!ctx.defaults().link.force);
  Ok(())
}

#[test]
fn subcontext_inherits_and_merges_parent_defaults() -> Result<(), DotfilesError> {
  let nanos = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap()
    .as_nanos();
  let tmp = std::env::temp_dir().join(format!(
    "dotfiles_ctx_defaults_{}_{}",
    std::process::id(),
    nanos
  ));
  fs::create_dir_all(&tmp).unwrap();

  let sub_yaml = tmp.join("sub.yaml");
  let main_yaml = tmp.join("main.yaml");
  fs::write(
    &sub_yaml,
    "\
defaults:
  link:
    force: false
steps:
  - create:
      - some_dir
",
  )
  .unwrap();
  fs::write(
    &main_yaml,
    "\
defaults:
  create:
    create_parent_dirs: true
  link:
    force: true
    relink: true
steps:
  - subconfig:
      - sub.yaml
",
  )
  .unwrap();

  let mut ctx = Context::try_from(main_yaml.as_path())?;
  ctx.parse_file()?;

  match &ctx.steps()[0] {
    Step::Subconfig(sub) => {
      assert!(sub.defaults().create.create_parent_dirs);
      assert!(sub.defaults().link.relink);
      assert!(!sub.defaults().link.force);
    }
    _ => panic!("expected Subconfig step"),
  }

  fs::remove_dir_all(&tmp).unwrap();
  Ok(())
}

#[test]
fn invalid_subconfig_entry_attaches_offending_yaml_node() -> Result<(), DotfilesError> {
  let nanos = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap()
    .as_nanos();
  let tmp = std::env::temp_dir().join(format!(
    "dotfiles_ctx_invalid_subconfig_{}_{}",
    std::process::id(),
    nanos
  ));
  fs::create_dir_all(&tmp).unwrap();

  let main_yaml = tmp.join("main.yaml");
  fs::write(
    &main_yaml,
    "\
steps:
  - subconfig:
      - nested_key: value
",
  )
  .unwrap();

  let mut ctx = Context::try_from(main_yaml.as_path())?;
  let err = ctx.parse_file().unwrap_err();
  fs::remove_dir_all(&tmp).unwrap();

  match err.error_type() {
    ErrorType::UnexpectedYamlTypeError { encountered, .. } => {
      assert!(
        matches!(encountered.as_ref(), StrictYaml::Hash(_)),
        "expected offending Hash node, got {encountered:?}"
      );
    }
    other => panic!("expected UnexpectedYamlTypeError, got {other:?}"),
  }
  Ok(())
}

fn get_test_file(file_name: &str) -> PathBuf {
  let base_dir = env!("CARGO_MANIFEST_DIR");
  let mut file: PathBuf = PathBuf::from_str(base_dir).unwrap();
  file.push("resources/tests");
  file.push(file_name);
  file
}
