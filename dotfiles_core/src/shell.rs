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

//! Helpers for generating POSIX-compliant shell script commands.

use std::path::{Path, PathBuf};

use crate::action::CI_ENV_VARS;
use crate::error::{DotfilesError, ErrorType};
use crate::path::convert_path_to_absolute;

/// Escapes a string so it is treated as a single literal word by a POSIX shell (`/bin/sh`).
///
/// Strings composed exclusively of safe shell characters are returned unquoted for readability;
/// all other strings (including empty strings) are single-quoted with embedded single quotes
/// escaped as `'\''`.
pub fn shell_escape(value: &str) -> String {
  if value.is_empty() {
    return "''".to_owned();
  }
  if value.chars().all(|c| {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | ':' | '@' | '+' | ',' | '=')
  }) {
    return value.to_owned();
  }
  format!("'{}'", value.replace('\'', "'\\''"))
}

/// Formats a path for use in a POSIX shell script, preserving `~` prefixes as `"$HOME"` and
/// resolving relative paths against `current_dir`.
pub fn shell_escape_path(path: &str, current_dir: &Path) -> Result<String, DotfilesError> {
  if path == "~" {
    return Ok("\"$HOME\"".to_owned());
  }
  if let Some(rest) = path.strip_prefix("~/") {
    if rest.is_empty() {
      return Ok("\"$HOME\"".to_owned());
    }
    return Ok(format!("\"$HOME\"/{}", shell_escape(rest)));
  }

  let abs_path = convert_path_to_absolute(&PathBuf::from(path), Some(current_dir))?;
  let abs_str = abs_path.to_str().ok_or_else(|| {
    DotfilesError::from(
      format!("Path {:?} contains invalid UTF-8", abs_path),
      ErrorType::CoreError,
    )
  })?;
  Ok(shell_escape(abs_str))
}

/// Returns the parent directory of `path` formatted for a POSIX shell script, preserving `~`
/// prefixes as `"$HOME"` and resolving relative paths against `current_dir`.
pub fn shell_escape_parent_path(
  path: &str,
  current_dir: &Path,
) -> Result<Option<String>, DotfilesError> {
  if path == "~" {
    return Ok(None);
  }
  if path.starts_with("~/") {
    return Path::new(path)
      .parent()
      .and_then(|parent| parent.to_str())
      .map(|parent_str| shell_escape_path(parent_str, current_dir))
      .transpose();
  }
  let abs_path = convert_path_to_absolute(&PathBuf::from(path), Some(current_dir))?;
  abs_path
    .parent()
    .map(|parent| {
      let parent_str = parent.to_str().ok_or_else(|| {
        DotfilesError::from(
          format!("Path {:?} contains invalid UTF-8", parent),
          ErrorType::CoreError,
        )
      })?;
      Ok(shell_escape(parent_str))
    })
    .transpose()
}

/// Returns a POSIX shell function `is_running_in_ci` that checks all environment variables in
/// [`CI_ENV_VARS`].
pub fn ci_check_shell_function() -> String {
  let checks: Vec<String> = CI_ENV_VARS
    .iter()
    .map(|var| format!("  [ -n \"${{{var}+x}}\" ]"))
    .collect();
  format!("is_running_in_ci() {{\n{}\n}}", checks.join(" || \\\n"))
}

/// Returns a POSIX shell function `resolve_symlink_target` that recursively resolves symlinks.
pub fn resolve_symlink_target_shell_function() -> String {
  [
    "resolve_symlink_target() {",
    "  _t=\"$1\"",
    "  while [ -L \"$_t\" ]; do",
    "    _next=\"$(readlink \"$_t\")\"",
    "    case \"$_next\" in",
    "      /*) _t=\"$_next\" ;;",
    "      *) _t=\"$(dirname \"$_t\")/$_next\" ;;",
    "    esac",
    "  done",
    "  printf '%s\\n' \"$_t\"",
    "}",
  ]
  .join("\n")
}
