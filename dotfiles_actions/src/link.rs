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

//! This module contains the [LinkAction] that creates a new symlink
//! when executed

use derivative::Derivative;
use dotfiles_core::error::DotfilesError;
use dotfiles_core::error::ErrorType;
use dotfiles_core::path::convert_path_to_absolute;
use dotfiles_core::path::normalize_path;
use dotfiles_core::shell::{
  MAX_SYMLINK_HOPS, shell_escape, shell_escape_relative_parent_path, shell_escape_relative_path,
  shell_escape_runtime_absolute_path,
};
use dotfiles_core::yaml_util;
use dotfiles_core::{Action, action::SKIP_IN_CI_SETTING};
use filesystem::FakeFileSystem;
use filesystem::FileSystem;
use filesystem::OsFileSystem;
use filesystem::UnixFileSystem;
use getset::CopyGetters;
use getset::Getters;
use log::{debug, info, trace};
use std::io;
use std::io::ErrorKind;
use std::path::Path;
use std::path::PathBuf;
use strict_yaml_rust::StrictYaml;

/// Path setting (path of the symlink)
pub const PATH_SETTING: &str = "path";
/// Target setting (path to the file the symlink points to)
pub const TARGET_SETTING: &str = "target";
/// Force setting, replaces any other file or directory
pub const FORCE_SETTING: &str = "force";
/// Relink setting, if true the action relinks an existing symlink
/// (applies if force is false)
pub const RELINK_SETTING: &str = "relink";
/// Create parent dirs if they don't exist
pub const CREATE_PARENT_DIRS_SETTING: &str = "create_parent_dirs";
/// Create the symlink even if the target file does not exist
pub const IGNORE_MISSING_TARGET_SETTING: &str = "ignore_missing_target";
/// Resolves the target if it is a symlink and uses the final target file as the target.
pub const RESOLVE_SYMLINK_TARGET_SETTING: &str = "resolve_symlink_target";

/// Default settings for [`LinkAction`].
#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
pub struct LinkDefaults {
  /// Replaces any existing file, directory, or symlink at the destination path.
  pub force: bool,
  /// Recreates an existing symlink at the destination path (when `force` is `false`).
  pub relink: bool,
  /// Creates parent directories if they do not exist already.
  pub create_parent_dirs: bool,
  /// Succeeds even if the target does not exist.
  pub ignore_missing_target: bool,
  /// Resolves symlink targets to their concrete destination.
  pub resolve_symlink_target: bool,
  /// Skips actions if running in a CI environment.
  pub skip_in_ci: bool,
}

impl LinkDefaults {
  /// Applies default overrides from a YAML hash.
  pub fn apply_yaml(&mut self, yaml: &StrictYaml) -> Result<(), DotfilesError> {
    yaml_util::process_yaml_hash_until_first_err(yaml, |key, value| match key.as_str() {
      FORCE_SETTING => {
        self.force = yaml_util::parse_as_boolean(value)?;
        Ok(())
      }
      RELINK_SETTING => {
        self.relink = yaml_util::parse_as_boolean(value)?;
        Ok(())
      }
      CREATE_PARENT_DIRS_SETTING => {
        self.create_parent_dirs = yaml_util::parse_as_boolean(value)?;
        Ok(())
      }
      IGNORE_MISSING_TARGET_SETTING => {
        self.ignore_missing_target = yaml_util::parse_as_boolean(value)?;
        Ok(())
      }
      RESOLVE_SYMLINK_TARGET_SETTING => {
        self.resolve_symlink_target = yaml_util::parse_as_boolean(value)?;
        Ok(())
      }
      SKIP_IN_CI_SETTING => {
        self.skip_in_ci = yaml_util::parse_as_boolean(value)?;
        Ok(())
      }
      _ => Err(DotfilesError::from(
        format!("Action type `link` could not parse settings, unknown setting: {key}"),
        ErrorType::InconsistentConfigurationError,
      )),
    })
  }
}

/// [LinkAction] creates a new symlink `path` that points to `target`.
///
/// It is equivalent to running `ln -s <target> <path>`
#[derive(Derivative, Getters, CopyGetters)]
#[derivative(Debug, PartialEq)]
pub struct LinkAction<F: FileSystem + UnixFileSystem> {
  /// Skips this action if it is running in a CI environment.
  skip_in_ci: bool,
  /// FileSystem to use to create the symlink.
  ///
  /// Having a filesystem instance here allows us to use fakes/mocks to use
  /// in unit tests.
  #[derivative(Debug = "ignore", PartialEq = "ignore")]
  fs: F,
  /// Path of the new symlink
  #[getset(get = "pub")]
  path: String,
  /// Path that the symlink points to.
  #[getset(get = "pub")]
  target: String,
  /// Force to re-create the symlink if it exists already
  #[getset(get_copy = "pub")]
  relink: bool,
  /// Force to replace an existing file or directory when executed.
  #[getset(get_copy = "pub")]
  force: bool,
  /// Create all parent directories if they do not exist already
  #[getset(get_copy = "pub")]
  create_parent_dirs: bool,
  /// Succeed even if `target` doesn't point to an existing file or dir.
  #[getset(get_copy = "pub")]
  ignore_missing_target: bool,
  /// If the target is another symlink, resolve the ultimate concrete file
  /// or directory that it points to and make it the target
  #[getset(get_copy = "pub")]
  resolve_symlink_target: bool,
  /// Current directory that will be used to determine relative file locations if necessary. It
  /// must match the parent directory of the configuration file that declared this action.
  current_dir: PathBuf,
}

/// A native link action that works on the real filesystem.
pub type NativeLinkAction = LinkAction<OsFileSystem>;
/// A fake link action that works on a fake test filesystem.
pub type FakeLinkAction = LinkAction<FakeFileSystem>;

impl<F: FileSystem + UnixFileSystem> LinkAction<F> {
  /// Constructs a new [LinkAction]
  pub fn new(
    fs: F,
    path: String,
    target: String,
    options: LinkDefaults,
    current_dir: PathBuf,
  ) -> Self {
    let action = Self {
      skip_in_ci: options.skip_in_ci,
      fs,
      path,
      target,
      relink: options.relink,
      force: options.force,
      create_parent_dirs: options.create_parent_dirs,
      ignore_missing_target: options.ignore_missing_target,
      resolve_symlink_target: options.resolve_symlink_target,
      current_dir,
    };
    trace!("Creating new {action:?}");
    action
  }
}

impl<F: FileSystem + UnixFileSystem> Action for LinkAction<F> {
  fn execute(&self) -> Result<(), DotfilesError> {
    fn create_symlink<F: FileSystem + UnixFileSystem>(
      fs: &'_ F,
      action: &'_ LinkAction<F>,
      path: PathBuf,
      mut target: PathBuf,
    ) -> io::Result<bool> {
      if action.resolve_symlink_target() && fs.get_symlink_src(&target).is_ok() {
        fn resolve_symlink_target<F: FileSystem + UnixFileSystem>(
          fs: &'_ F,
          start_path: &Path,
        ) -> io::Result<PathBuf> {
          let mut current = start_path.to_path_buf();
          for _ in 0..=MAX_SYMLINK_HOPS {
            match fs.get_symlink_src(&current) {
              Ok(link_target) => {
                current = if link_target.is_absolute() {
                  link_target
                } else if let Some(parent) = current.parent() {
                  parent.join(link_target)
                } else {
                  link_target
                };
              }
              Err(e)
                if [
                  ErrorKind::IsADirectory,
                  ErrorKind::InvalidInput,
                  ErrorKind::NotFound,
                ]
                .contains(&e.kind()) =>
              {
                return Ok(current);
              }
              Err(e) => return Err(e),
            }
          }
          Err(io::Error::new(
            ErrorKind::InvalidInput,
            format!(
              "Too many levels of symbolic links while resolving {}",
              start_path.display()
            ),
          ))
        }
        let resolved = resolve_symlink_target(fs, &target)?;
        debug!(
          "Resolved symlink target {} -> {}",
          target.display(),
          resolved.display()
        );
        target = resolved;
      }

      let target_exists = fs.is_dir(&target) || fs.is_file(&target);
      if !target_exists && !action.ignore_missing_target() {
        return Err(io::Error::new(
          ErrorKind::NotFound,
          format!(
            "Couldn't find target file {target:?} to link to, use `ignore_missing_target` to ignore",
          ),
        ));
      }

      let existing_symlink_target = fs.get_symlink_src(&path).ok();
      if let Some(ref existing) = existing_symlink_target {
        let already_linked = *existing == target
          || (existing.is_absolute()
            && target.is_absolute()
            && normalize_path(existing) == normalize_path(&target));
        if already_linked {
          return Ok(false);
        }
      }

      if let Some(parent) = path.parent()
        && !fs.is_dir(parent)
        && action.create_parent_dirs()
      {
        debug!("Creating parent directories {}", parent.display());
        fs.create_dir_all(parent)?;
      }

      if existing_symlink_target.is_some() {
        if action.force() || action.relink() {
          debug!("Removing existing symlink {}", path.display());
          fs.remove_file(&path)?;
        } else {
          return Err(io::Error::new(
            ErrorKind::AlreadyExists,
            format!(
              "{:?} already exists. Use `force` to delete a file/directory or `relink` to recreate a symlink",
              path
            ),
          ));
        }
      } else if fs.is_dir(&path) {
        if action.force() {
          debug!("Removing existing directory {} (force)", path.display());
          fs.remove_dir_all(&path)?;
        } else {
          return Err(io::Error::new(
            ErrorKind::AlreadyExists,
            format!(
              "{:?} already exists. Use `force` to delete a file/directory or `relink` to recreate a symlink",
              path
            ),
          ));
        }
      } else if fs.is_file(&path) {
        if action.force() {
          debug!("Removing existing file {} (force)", path.display());
          fs.remove_file(&path)?;
        } else {
          return Err(io::Error::new(
            ErrorKind::AlreadyExists,
            format!(
              "{:?} already exists. Use `force` to delete a file/directory or `relink` to recreate a symlink",
              path
            ),
          ));
        }
      }

      fs.symlink(&target, &path)?;
      Ok(true)
    }
    let path = convert_path_to_absolute(Path::new(self.path()), Some(&self.current_dir))?;
    let target = convert_path_to_absolute(Path::new(self.target()), Some(&self.current_dir))?;
    match create_symlink(&self.fs, self, path, target) {
      Ok(true) => {
        info!("Created symlink {} -> {}", self.path, self.target);
        Ok(())
      }
      Ok(false) => {
        debug!(
          "Symlink {} -> {} already exists, skipping",
          self.path, self.target
        );
        Ok(())
      }
      Err(err) => Err(DotfilesError::from(
        format!(
          "Couldn't create symlink {} -> {}: {}",
          self.path, self.target, err
        ),
        ErrorType::FileSystemError { fs_error: err },
      )),
    }
  }

  fn skip_in_ci(&self) -> bool {
    self.skip_in_ci
  }

  fn generate_script(&self) -> Result<Vec<String>, DotfilesError> {
    let path = shell_escape_relative_path(self.path());
    let raw_target = shell_escape_runtime_absolute_path(self.target());
    let mut commands = Vec::new();

    let target_ref = if self.resolve_symlink_target() {
      commands.push(format!(
        "_target=\"$(resolve_symlink_target {raw_target})\""
      ));
      "\"$_target\"".to_owned()
    } else {
      raw_target
    };

    if !self.ignore_missing_target() {
      commands.push(format!(
        "[ -e {target_ref} ] || {{ printf 'Target %s does not exist\\n' {target_ref} >&2; exit 1; }}"
      ));
    }

    let mut link_block = vec![format!(
      "if [ ! -L {path} ] || [ \"$(readlink -- {path})\" != {target_ref} ]; then"
    )];

    if self.create_parent_dirs()
      && let Some(parent) = shell_escape_relative_parent_path(self.path())
    {
      link_block.push(format!("  mkdir -p -- {parent}"));
    }

    if self.force() {
      link_block.push(format!("  rm -rf -- {path}"));
    } else if self.relink() {
      link_block.push(format!(
        "  if [ -L {path} ]; then rm -f -- {path}; elif [ -e {path} ]; then printf '%s already exists\\n' {path} >&2; exit 1; fi"
      ));
    } else {
      link_block.push(format!(
        "  if [ -e {path} ] || [ -L {path} ]; then printf '%s already exists\\n' {path} >&2; exit 1; fi"
      ));
    }

    let log_msg = shell_escape(&format!(
      "Creating symlink {} -> {}",
      self.path(),
      self.target()
    ));
    link_block.push(format!("  printf '%s\\n' {log_msg}"));
    link_block.push(format!("  ln -s -- {target_ref} {path}"));
    link_block.push("fi".to_owned());
    commands.push(link_block.join("\n"));
    Ok(commands)
  }
}

/// Static parsing function to build a LinkAction from YAML and defaults context
pub fn parse_action<F: FileSystem + UnixFileSystem>(
  fs: F,
  defaults: &LinkDefaults,
  yaml: &StrictYaml,
  current_directory: &Path,
) -> Result<LinkAction<F>, DotfilesError> {
  if let StrictYaml::Hash(hash) = yaml {
    if hash.len() == 1 {
      return parse_shortened_action(fs, defaults, yaml, current_directory);
    }
    parse_full_action(fs, defaults, yaml, current_directory)
  } else {
    Err(DotfilesError::from_wrong_yaml(
      "StrictYaml passed to configure a Link action is not a Hash".into(),
      yaml.to_owned(),
      StrictYaml::Hash(Default::default()),
    ))
  }
}

fn parse_full_action<F: FileSystem + UnixFileSystem>(
  fs: F,
  defaults: &LinkDefaults,
  yaml: &StrictYaml,
  current_dir: &Path,
) -> Result<LinkAction<F>, DotfilesError> {
  yaml_util::validate_yaml_hash_keys(
    "link",
    yaml,
    &[
      PATH_SETTING,
      TARGET_SETTING,
      FORCE_SETTING,
      RELINK_SETTING,
      CREATE_PARENT_DIRS_SETTING,
      IGNORE_MISSING_TARGET_SETTING,
      RESOLVE_SYMLINK_TARGET_SETTING,
      SKIP_IN_CI_SETTING,
    ],
  )?;
  let path = yaml_util::get_string_from_yaml_hash(PATH_SETTING, yaml)?;
  let target = yaml_util::get_string_from_yaml_hash(TARGET_SETTING, yaml)?;
  let options = LinkDefaults {
    force: yaml_util::get_optional_boolean_from_yaml_hash(FORCE_SETTING, yaml)?
      .unwrap_or(defaults.force),
    relink: yaml_util::get_optional_boolean_from_yaml_hash(RELINK_SETTING, yaml)?
      .unwrap_or(defaults.relink),
    create_parent_dirs: yaml_util::get_optional_boolean_from_yaml_hash(
      CREATE_PARENT_DIRS_SETTING,
      yaml,
    )?
    .unwrap_or(defaults.create_parent_dirs),
    ignore_missing_target: yaml_util::get_optional_boolean_from_yaml_hash(
      IGNORE_MISSING_TARGET_SETTING,
      yaml,
    )?
    .unwrap_or(defaults.ignore_missing_target),
    resolve_symlink_target: yaml_util::get_optional_boolean_from_yaml_hash(
      RESOLVE_SYMLINK_TARGET_SETTING,
      yaml,
    )?
    .unwrap_or(defaults.resolve_symlink_target),
    skip_in_ci: yaml_util::get_optional_boolean_from_yaml_hash(SKIP_IN_CI_SETTING, yaml)?
      .unwrap_or(defaults.skip_in_ci),
  };

  Ok(LinkAction::new(
    fs,
    path,
    target,
    options,
    current_dir.to_owned(),
  ))
}

fn parse_shortened_action<F: FileSystem + UnixFileSystem>(
  fs: F,
  defaults: &LinkDefaults,
  yaml: &StrictYaml,
  current_dir: &Path,
) -> Result<LinkAction<F>, DotfilesError> {
  if let StrictYaml::Hash(hash) = yaml
    && let Some((StrictYaml::String(path), StrictYaml::String(target))) = hash.front()
  {
    return Ok(LinkAction::new(
      fs,
      path.clone(),
      target.clone(),
      *defaults,
      current_dir.to_owned(),
    ));
  }
  Err(DotfilesError::from_wrong_yaml(
    "StrictYaml passed to configure a short Link action is not a hash of string to string, cant parse"
      .into(),
    yaml.to_owned(),
    StrictYaml::Hash(Default::default()),
  ))
}
