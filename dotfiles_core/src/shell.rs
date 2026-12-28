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

use std::path::Path;

use crate::action::CI_ENV_VARS;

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

/// Formats a path for use in a POSIX shell script relative to the current working directory.
///
/// Preserves `~` prefixes as `"$HOME"` and leaves relative paths relative (assuming `$PWD` is the
/// directory of the corresponding configuration file).
pub fn shell_escape_relative_path(path: &str) -> String {
  if path == "~" {
    return "\"$HOME\"".to_owned();
  }
  if let Some(rest) = path.strip_prefix("~/") {
    if rest.is_empty() {
      return "\"$HOME\"".to_owned();
    }
    return format!("\"$HOME\"/{}", shell_escape(rest));
  }
  shell_escape(path)
}

/// Formats a path so that it resolves to an absolute path at runtime in a POSIX shell script,
/// without hardcoding any host-specific path prefix.
///
/// * `~` / `~/...` -> `"$HOME"` / `"$HOME"/...`
/// * Relative paths -> `"$PWD"` / `"$PWD"/...`
/// * Explicit absolute paths -> escaped as-is
pub fn shell_escape_runtime_absolute_path(path: &str) -> String {
  if path == "~" {
    return "\"$HOME\"".to_owned();
  }
  if let Some(rest) = path.strip_prefix("~/") {
    if rest.is_empty() {
      return "\"$HOME\"".to_owned();
    }
    return format!("\"$HOME\"/{}", shell_escape(rest));
  }
  if Path::new(path).is_absolute() {
    return shell_escape(path);
  }
  let trimmed = path.strip_prefix("./").unwrap_or(path);
  if trimmed.is_empty() || trimmed == "." {
    return "\"$PWD\"".to_owned();
  }
  format!("\"$PWD\"/{}", shell_escape(trimmed))
}

/// Returns the parent directory of `path` formatted relative to the current working directory for
/// a POSIX shell script, or `None` if no parent directory needs to be created (e.g., `~`, `/`, or
/// a single-component relative path in the current directory).
pub fn shell_escape_relative_parent_path(path: &str) -> Option<String> {
  if path == "~" {
    return None;
  }
  if path.starts_with("~/") {
    return Path::new(path)
      .parent()
      .and_then(|parent| parent.to_str())
      .map(shell_escape_relative_path);
  }
  let parent = Path::new(path).parent()?;
  let parent_str = parent.to_str()?;
  if parent_str.is_empty() || parent_str == "." {
    return None;
  }
  Some(shell_escape(parent_str))
}

/// Formats a `cd` command to change into `relative_dir`, using `--` if the path starts with `-`.
pub fn shell_cd_command(relative_dir: &str) -> String {
  let escaped = shell_escape(relative_dir);
  if relative_dir.starts_with('-') {
    format!("cd -- {escaped}")
  } else {
    format!("cd {escaped}")
  }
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
