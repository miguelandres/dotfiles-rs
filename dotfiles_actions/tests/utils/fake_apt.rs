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

use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Temporary directory with fake `dpkg-query` and `sudo` binaries for testing `apt` actions.
pub struct FakeAptEnv {
  root: PathBuf,
  /// Directory containing the fake `dpkg-query` and `sudo` executables.
  pub bin_dir: PathBuf,
  /// Directory storing fake installation state and `apt.log`.
  pub state_dir: PathBuf,
}

impl FakeAptEnv {
  /// Creates a new isolated fake `apt` environment under the system temp directory.
  pub fn new(prefix: &str) -> Self {
    let nanos = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .unwrap()
      .as_nanos();
    let root = env::temp_dir().join(format!("{prefix}_{}_{nanos}", std::process::id()));
    let bin_dir = root.join("bin");
    let state_dir = root.join("state");
    fs::create_dir_all(&bin_dir).unwrap();
    fs::create_dir_all(&state_dir).unwrap();

    let fake_dpkg_query = bin_dir.join("dpkg-query");
    fs::write(
      &fake_dpkg_query,
      format!(
        r#"#!/bin/sh
set -eu
STATE="{}"
shift 2 # -W -f=...
missing=0
for pkg in "$@"; do
  if grep -qxF -- "$pkg" "$STATE/installed" 2>/dev/null; then
    printf '%s\tinstall ok installed\n' "$pkg"
  else
    missing=1
  fi
done
exit "$missing"
"#,
        state_dir.display()
      ),
    )
    .unwrap();
    fs::set_permissions(&fake_dpkg_query, fs::Permissions::from_mode(0o755)).unwrap();

    let fake_sudo = bin_dir.join("sudo");
    fs::write(
      &fake_sudo,
      format!(
        r#"#!/bin/sh
set -eu
STATE="{}"
shift 3 # apt install -y
for pkg in "$@"; do
  if grep -qxF -- "$pkg" "$STATE/installed" 2>/dev/null; then
    echo "ERROR: $pkg already installed" >&2
    exit 1
  fi
  echo "$pkg" >> "$STATE/installed"
  echo "install $pkg" >> "$STATE/apt.log"
done
"#,
        state_dir.display()
      ),
    )
    .unwrap();
    fs::set_permissions(&fake_sudo, fs::Permissions::from_mode(0o755)).unwrap();

    Self {
      root,
      bin_dir,
      state_dir,
    }
  }

  /// Returns a `PATH` value with [`Self::bin_dir`] prepended to the current `PATH`.
  pub fn path_env(&self) -> String {
    format!(
      "{}:{}",
      self.bin_dir.display(),
      env::var("PATH").unwrap_or_default()
    )
  }
}

impl Drop for FakeAptEnv {
  fn drop(&mut self) {
    let _ = fs::remove_dir_all(&self.root);
  }
}
