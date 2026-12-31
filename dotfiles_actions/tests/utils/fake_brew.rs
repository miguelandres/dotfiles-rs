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

/// Temporary directory with fake `brew` (and `mas`) binaries for testing `brew` actions.
pub struct FakeBrewEnv {
  root: PathBuf,
  /// Directory containing the fake `brew` (and `mas`) executables.
  pub bin_dir: PathBuf,
  /// Directory storing fake installation state, `brew.log`, and `mas.log`.
  pub state_dir: PathBuf,
}

impl FakeBrewEnv {
  /// Creates a new isolated fake `brew` environment under the system temp directory.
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

    let fake_brew = bin_dir.join("brew");
    fs::write(
      &fake_brew,
      format!(
        r#"#!/bin/sh
set -eu
STATE="{}"
LOG="$STATE/brew.log"
cmd="$1"; shift
case "$cmd" in
  tap)
    if [ $# -eq 0 ]; then
      if [ -f "$STATE/taps" ]; then
        cat "$STATE/taps"
      fi
    else
      tap_norm="$(printf '%s' "$1" | tr '[:upper:]' '[:lower:]' | sed 's|/homebrew-|/|')"
      echo "tap $*" >> "$LOG"
      grep -qxF -- "$tap_norm" "$STATE/taps" 2>/dev/null || echo "$tap_norm" >> "$STATE/taps"
    fi
    ;;
  trust)
    echo "$cmd $*" >> "$LOG"
    ;;
  list)
    kind="$1"; arg="$2"
    if [ "$arg" = "-1" ]; then
      if [ -f "$STATE/installed" ]; then
        awk -F: -v k="$kind" '$1 == k {{ print $2 }}' "$STATE/installed"
      fi
    else
      echo "slow_list $kind $arg" >> "$LOG"
      grep -qxF -- "$kind:$arg" "$STATE/installed" 2>/dev/null
    fi
    ;;
  install)
    kind="--formula"
    if [ "$1" = "--cask" ]; then
      kind="--cask"
      shift
    fi
    while [ $# -gt 0 ]; do
      case "$1" in
        --force|--adopt) shift ;;
        *)
          if grep -qxF -- "$kind:$1" "$STATE/installed" 2>/dev/null; then
            echo "ERROR: $kind $1 already installed" >&2
            exit 1
          fi
          echo "$kind:$1" >> "$STATE/installed"
          echo "install $kind $1" >> "$LOG"
          shift
          ;;
      esac
    done
    ;;
esac
"#,
        state_dir.display()
      ),
    )
    .unwrap();
    fs::set_permissions(&fake_brew, fs::Permissions::from_mode(0o755)).unwrap();

    let fake_mas = bin_dir.join("mas");
    fs::write(
      &fake_mas,
      format!(
        r#"#!/bin/sh
set -eu
STATE="{}"
LOG="$STATE/mas.log"
cmd="$1"; shift
case "$cmd" in
  list)
    if [ -f "$STATE/mas_installed" ]; then
      while IFS= read -r id; do
        printf '  %s  AppName (1.0)\n' "$id"
      done < "$STATE/mas_installed"
    fi
    ;;
  install)
    for id in "$@"; do
      if grep -qxF "$id" "$STATE/mas_installed" 2>/dev/null; then
        echo "ERROR: mas $id already installed" >&2
        exit 1
      fi
      echo "$id" >> "$STATE/mas_installed"
      echo "install $id" >> "$LOG"
    done
    ;;
esac
"#,
        state_dir.display()
      ),
    )
    .unwrap();
    fs::set_permissions(&fake_mas, fs::Permissions::from_mode(0o755)).unwrap();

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

impl Drop for FakeBrewEnv {
  fn drop(&mut self) {
    let _ = fs::remove_dir_all(&self.root);
  }
}
