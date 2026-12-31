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

//! Contains helpful functions to deal with paths in the context of parsing them for dotfiles
//! configs.

#[cfg(unix)]
use std::env::home_dir;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Component, Path, PathBuf};

use crate::error::{DotfilesError, ErrorType};

/// Converts a file path to absolute if it is relative. If `current_dir` is provided it uses it for
/// the base dir, otherwise it relies on [std::env::current_dir()]
pub fn convert_path_to_absolute(
  file_name: &Path,
  current_dir: Option<&Path>,
) -> Result<PathBuf, DotfilesError> {
  let path = process_home_dir_in_path(&PathBuf::from(file_name));
  Ok(if path.is_absolute() {
    path
  } else {
    let mut new_path = current_dir.map_or_else(
      || std::env::current_dir().map_err(DotfilesError::from_io_error),
      |dir| Ok(dir.to_owned()),
    )?;
    if new_path.is_relative() {
      return Err(DotfilesError::from(
        format!(
          "convert_path_to_absolute got a base dir of {} which is not absolute",
          new_path.display()
        ),
        ErrorType::CoreError,
      ));
    }
    new_path.push(path);
    new_path
  })
}

/// Checks for `~` and replaces it with the user's home directory if available.
///
/// Returns `value` unchanged if it does not start with `~` or if the home directory cannot be
/// determined.
pub fn process_home_dir_in_path(value: &Path) -> PathBuf {
  #[cfg(unix)]
  if let Some(Component::Normal(component)) = value.components().next()
    && component == "~"
    && let Some(mut new_path) = home_dir()
  {
    // Starts with ~/, should be replaced by home directory
    let rest_of_path: PathBuf = value.components().skip(1).collect();
    new_path.push(rest_of_path);

    return new_path;
  }
  value.to_owned()
}

/// Lexically normalizes a path by removing `.` components and resolving `..` components where
/// possible, without accessing the filesystem.
pub fn normalize_path(path: &Path) -> PathBuf {
  let mut components = Vec::new();
  for component in path.components() {
    match component {
      Component::CurDir => {}
      Component::ParentDir => match components.last() {
        Some(Component::Normal(_)) => {
          components.pop();
        }
        Some(Component::RootDir) | Some(Component::Prefix(_)) => {}
        _ => components.push(component),
      },
      _ => components.push(component),
    }
  }
  if components.is_empty() {
    PathBuf::from(".")
  } else {
    components.iter().collect()
  }
}

/// Computes a relative path from directory `from` to `to` using lexical normalization.
///
/// Returns `None` if one path is absolute and the other is relative, or if they have incompatible
/// root prefixes.
pub fn relative_path(from: &Path, to: &Path) -> Option<PathBuf> {
  let from_norm = normalize_path(from);
  let to_norm = normalize_path(to);

  if from_norm.is_absolute() != to_norm.is_absolute() {
    return None;
  }

  let from_comps: Vec<Component> = from_norm.components().collect();
  let to_comps: Vec<Component> = to_norm.components().collect();

  let mut common = 0;
  while common < from_comps.len()
    && common < to_comps.len()
    && from_comps[common] == to_comps[common]
  {
    common += 1;
  }

  // On platforms with prefixes (e.g. drive letters), ensure prefixes matched.
  if matches!(from_comps.first(), Some(Component::Prefix(_))) && common == 0 {
    return None;
  }

  let mut result = PathBuf::new();
  for comp in &from_comps[common..] {
    if matches!(comp, Component::Normal(_)) {
      result.push("..");
    }
  }
  for comp in &to_comps[common..] {
    result.push(comp.as_os_str());
  }

  if result.as_os_str().is_empty() {
    Some(PathBuf::from("."))
  } else {
    Some(result)
  }
}

/// Returns `true` if `path` exists as a regular file (following symlinks) with at least one
/// executable permission bit set.
#[cfg(unix)]
pub fn is_executable_file(path: &Path) -> bool {
  std::fs::metadata(path)
    .is_ok_and(|meta| meta.is_file() && (meta.permissions().mode() & 0o111 != 0))
}

/// Searches `PATH` for an executable named `program`, returning the first matching path.
#[cfg(unix)]
pub fn find_executable_in_path(program: &str) -> Option<PathBuf> {
  let path_var = std::env::var_os("PATH")?;
  std::env::split_paths(&path_var)
    .map(|dir| dir.join(program))
    .find(|candidate| is_executable_file(candidate))
}
