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

//! This module contains the [CreateAction] that creates a new directory
//! when executed

use dotfiles_core::error::DotfilesError;
use dotfiles_core::path::convert_path_to_absolute;
use dotfiles_core::shell::{shell_escape, shell_escape_relative_path};
use dotfiles_core::yaml_util::YamlHashReader;
use dotfiles_core::{Action, action::SKIP_IN_CI_SETTING};
use filesystem::FakeFileSystem;
use filesystem::FileSystem;
use filesystem::OsFileSystem;

use getset::{CopyGetters, Getters};
use log::{debug, info, trace};

use std::fmt;
use std::io::ErrorKind;
use std::path::Path;
use std::path::PathBuf;
use strict_yaml_rust::StrictYaml;

/// Constant for the name of the [`create_parent_dirs`](CreateAction::create_parent_dirs) Setting
/// which forces to create all parent directories if necessary.
pub const CREATE_PARENT_DIRS_SETTING: &str = "create_parent_dirs";
/// Constant for the name of the [`directory`](CreateAction::directory) argument that contains the
/// name of the directory to create
pub const DIR_SETTING: &str = "dir";

/// Default settings for [`CreateAction`].
#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
pub struct CreateDefaults {
  /// Creates parent directories if they do not exist already.
  pub create_parent_dirs: bool,
  /// Skips actions if running in a CI environment.
  pub skip_in_ci: bool,
}

impl CreateDefaults {
  /// Applies default overrides from a YAML hash.
  pub fn apply_yaml(&mut self, yaml: &StrictYaml) -> Result<(), DotfilesError> {
    let mut reader = YamlHashReader::new(yaml)?;
    self.create_parent_dirs =
      reader.bool_or(CREATE_PARENT_DIRS_SETTING, self.create_parent_dirs)?;
    self.skip_in_ci = reader.bool_or(SKIP_IN_CI_SETTING, self.skip_in_ci)?;
    reader.finish("create")
  }
}

/// [CreateAction] creates a new [directory](CreateAction::directory) when executed
#[derive(Getters, CopyGetters)]
pub struct CreateAction<F: FileSystem> {
  /// Skips this action if it is running in a CI environment.
  skip_in_ci: bool,
  /// FileSystem to use to create the directory.
  ///
  /// Having a filesystem instance here allows us to use fakes/mocks to use
  /// in unit tests.
  fs: F,
  /// Directory to create. Can be absolute or relative.
  #[getset(get = "pub")]
  directory: String,
  /// Force creation of the directory and all its parents if they do not
  /// exist already.
  ///
  /// Setting [`create_parent_dirs`](CreateAction::create_parent_dirs) to `true` is equivalent to
  /// using the `-p` flag in `mkdir`.
  #[getset(get_copy = "pub")]
  create_parent_dirs: bool,
  /// Current directory that will be used to determine relative file locations if necessary. It
  /// must match the parent directory of the configuration file that declared this action.
  #[getset(get = "pub")]
  current_dir: PathBuf,
}

/// A native create action that works on the real filesystem.
pub type NativeCreateAction = CreateAction<OsFileSystem>;
/// A Fake create action that works on a fake test filesystem.
pub type FakeCreateAction = CreateAction<FakeFileSystem>;

impl<F: FileSystem> fmt::Debug for CreateAction<F> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("CreateAction")
      .field("skip_in_ci", &self.skip_in_ci)
      .field("directory", &self.directory)
      .field("create_parent_dirs", &self.create_parent_dirs)
      .field("current_dir", &self.current_dir)
      .finish()
  }
}

impl<F: FileSystem> PartialEq for CreateAction<F> {
  fn eq(&self, other: &Self) -> bool {
    self.skip_in_ci == other.skip_in_ci
      && self.directory == other.directory
      && self.create_parent_dirs == other.create_parent_dirs
      && self.current_dir == other.current_dir
  }
}

impl<F: FileSystem> CreateAction<F> {
  /// Constructs a new instance of CreateAction
  pub fn new(
    fs: F,
    skip_in_ci: bool,
    directory: String,
    create_parent_dirs: bool,
    current_dir: PathBuf,
  ) -> Self {
    let action = CreateAction {
      skip_in_ci,
      fs,
      directory,
      create_parent_dirs,
      current_dir,
    };
    trace!("Creating new {action:?}");
    action
  }
}

impl<F: FileSystem> Action for CreateAction<F> {
  fn name(&self) -> &'static str {
    "create"
  }

  /// Creates the [`directory`](CreateAction::directory).
  ///
  /// If the directory already exists, this action succeeds without modifying it.
  ///
  /// # Errors
  /// - The parent directory does not exist and
  ///   [`create_parent_dirs`](CreateAction::create_parent_dirs) is false.
  /// - There is already a non-directory file or broken symlink with the same name.
  /// - Permission denied.
  fn execute(&self) -> Result<(), DotfilesError> {
    /// Creates `directory` on `fs`, expanding a leading `~` and resolving relative paths against
    /// `current_dir`.
    ///
    /// When `create_parent_dirs` is `true`, missing parent directories are created as well.
    ///
    /// Returns `Ok(true)` if the directory was newly created, or `Ok(false)` if it already existed
    /// (including if it was created concurrently between the existence check and creation).
    ///
    /// # Errors
    /// - Relative path resolution fails.
    /// - A parent directory does not exist and `create_parent_dirs` is `false`.
    /// - A non-directory file or broken symlink already exists at the target path.
    /// - Directory creation fails with an I/O error (for example, permission denied).
    fn create_dir<F: FileSystem>(
      fs: &'_ F,
      directory: &str,
      create_parent_dirs: bool,
      current_dir: &Path,
    ) -> Result<bool, DotfilesError> {
      let path = convert_path_to_absolute(Path::new(directory), Some(current_dir))?;
      if fs.is_dir(&path) {
        return Ok(false);
      }
      let result = if create_parent_dirs {
        fs.create_dir_all(&path)
      } else {
        fs.create_dir(&path)
      };
      match result {
        Ok(()) => Ok(true),
        Err(io_error) if io_error.kind() == ErrorKind::AlreadyExists && fs.is_dir(&path) => {
          Ok(false)
        }
        Err(io_error) => Err(DotfilesError::from_io_error(io_error)),
      }
    }
    let created = create_dir(
      &self.fs,
      &self.directory,
      self.create_parent_dirs,
      &self.current_dir,
    )?;
    if created {
      info!("Created directory {}", self.directory);
    } else {
      debug!("Directory {} already exists, skipping", self.directory);
    }
    Ok(())
  }

  fn skip_in_ci(&self) -> bool {
    self.skip_in_ci
  }

  fn generate_script(&self) -> Result<Vec<String>, DotfilesError> {
    let path = shell_escape_relative_path(&self.directory);
    let dash_sep = if self.directory.starts_with('-') {
      "-- "
    } else {
      ""
    };
    let mkdir_cmd = if self.create_parent_dirs {
      format!("mkdir -p {dash_sep}{path}")
    } else {
      format!("mkdir {dash_sep}{path}")
    };
    let log_msg = shell_escape(&format!("Creating directory {}", self.directory));
    Ok(vec![
      [
        format!("if [ ! -d {path} ]; then"),
        format!("  printf '%s\\n' {log_msg}"),
        format!("  {mkdir_cmd}"),
        "fi".to_owned(),
      ]
      .join("\n"),
    ])
  }
}

/// Static parsing function to build a CreateAction from YAML and defaults context
pub fn parse_action<F: FileSystem>(
  fs: F,
  defaults: &CreateDefaults,
  yaml: &StrictYaml,
  current_dir: &Path,
) -> Result<CreateAction<F>, DotfilesError> {
  if let StrictYaml::String(dir) = yaml {
    return Ok(CreateAction::new(
      fs,
      defaults.skip_in_ci,
      dir.clone(),
      defaults.create_parent_dirs,
      current_dir.to_owned(),
    ));
  }
  let mut reader = YamlHashReader::new(yaml)?;
  let directory = reader.required_string(DIR_SETTING)?;
  let skip_in_ci = reader.bool_or(SKIP_IN_CI_SETTING, defaults.skip_in_ci)?;
  let create_parent_dirs =
    reader.bool_or(CREATE_PARENT_DIRS_SETTING, defaults.create_parent_dirs)?;
  reader.finish("create")?;
  Ok(CreateAction::new(
    fs,
    skip_in_ci,
    directory,
    create_parent_dirs,
    current_dir.to_owned(),
  ))
}
