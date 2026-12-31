#![cfg(test)]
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

use dotfiles_core::action::Action;
use dotfiles_core::error::DotfilesError;
use dotfiles_core::yaml_util::read_yaml_file;
use filesystem::FakeFileSystem;
use filesystem::FileSystem;
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};
use strict_yaml_rust::StrictYaml;

#[cfg(unix)]
pub mod fake_apt;
#[cfg(unix)]
pub mod fake_brew;

#[cfg(unix)]
pub use fake_apt::FakeAptEnv;
#[cfg(unix)]
pub use fake_brew::FakeBrewEnv;

/// Synchronizes tests that temporarily modify process environment variables.
pub static ENV_LOCK: Mutex<()> = Mutex::new(());

/// RAII guard that holds [`ENV_LOCK`] and restores modified environment variables when dropped.
pub struct EnvGuard {
  saved: Vec<(&'static str, Option<String>)>,
  _lock: MutexGuard<'static, ()>,
}

impl EnvGuard {
  /// Acquires [`ENV_LOCK`] for this test binary.
  pub fn lock() -> Self {
    let lock = ENV_LOCK.lock().unwrap_or_else(|err| err.into_inner());
    Self {
      saved: Vec::new(),
      _lock: lock,
    }
  }

  fn record_original(&mut self, key: &'static str) {
    if !self.saved.iter().any(|(saved_key, _)| *saved_key == key) {
      self.saved.push((key, env::var(key).ok()));
    }
  }

  /// Sets an environment variable and saves its prior value to be restored on drop.
  pub fn set(&mut self, key: &'static str, value: &str) {
    self.record_original(key);
    // SAFETY: Serialized across tests in this binary via `ENV_LOCK`.
    unsafe {
      env::set_var(key, value);
    }
  }

  /// Removes an environment variable and saves its prior value to be restored on drop.
  pub fn remove(&mut self, key: &'static str) {
    self.record_original(key);
    // SAFETY: Serialized across tests in this binary via `ENV_LOCK`.
    unsafe {
      env::remove_var(key);
    }
  }
}

impl Drop for EnvGuard {
  fn drop(&mut self) {
    for (key, prev) in self.saved.iter().rev() {
      // SAFETY: Protected by `_lock` (`ENV_LOCK`), which is dropped after this method returns.
      unsafe {
        match prev {
          Some(val) => env::set_var(key, val),
          None => env::remove_var(key),
        }
      }
    }
  }
}

/// Prepends `dir` to `PATH` while holding [`ENV_LOCK`], restoring it when the returned guard drops.
#[cfg(unix)]
pub fn prepend_to_path(dir: &Path) -> EnvGuard {
  let mut guard = EnvGuard::lock();
  let new_path = format!("{}:{}", dir.display(), env::var("PATH").unwrap_or_default());
  guard.set("PATH", &new_path);
  guard
}

/// Unique temporary directory that is automatically deleted on drop.
pub struct TempDir {
  path: PathBuf,
}

impl TempDir {
  /// Creates a new uniquely named temporary directory under `std::env::temp_dir()`.
  pub fn new(prefix: &str) -> Self {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .unwrap()
      .as_nanos();
    let path = env::temp_dir().join(format!("{prefix}_{}_{}_{}", std::process::id(), nanos, seq));
    fs::create_dir_all(&path).unwrap();
    Self { path }
  }

  /// Returns the path of the temporary directory.
  pub fn path(&self) -> &Path {
    &self.path
  }
}

impl Drop for TempDir {
  fn drop(&mut self) {
    let _ = fs::remove_dir_all(&self.path);
  }
}

pub fn check_action_fail<A: Action>(action: &A, error_message: String) {
  assert!(action.execute().is_err(), "{error_message}");
}

/// Reads a yaml file from test resources.
pub fn read_test_yaml(test_file_path: &str) -> Result<Vec<StrictYaml>, DotfilesError> {
  let base_dir = env!("CARGO_MANIFEST_DIR");
  let mut file: PathBuf = PathBuf::from_str(base_dir).unwrap();
  file.push("resources/tests");
  file.push(test_file_path);
  read_yaml_file(file.as_ref())
}

fn setup_fs_internal(fs: &FakeFileSystem) -> io::Result<()> {
  fs.create_dir_all("/home/user/")?;
  fs.create_dir("/system")?;
  fs.set_readonly("/system", true)?;
  fs.set_current_dir("/home/user/")?;
  Ok(())
}

/// Setups a test FakeFileSystem
pub fn setup_fs(fs: &FakeFileSystem) -> Result<(), DotfilesError> {
  if let Err(io_error) = setup_fs_internal(fs) {
    return Err(DotfilesError::from_io_error(io_error));
  }
  Ok(())
}
