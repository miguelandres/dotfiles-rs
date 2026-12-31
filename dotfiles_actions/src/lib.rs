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

#![warn(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![cfg_attr(not(test), warn(clippy::unwrap_used))]

//! This crate contains all concrete [actions](dotfiles_core::action::Action).
//! They are contained in each of the modules in this crate:
//!
//! - [apt]: Installs packages using apt.
//! - [brew]: A set of actions that act as wrappers around [homebrew](http://brew.sh).
//! - [create]: Creates a new directory
//! - [exec]: runs a command in the shell
//! - [homebrew_install]: installs [homebrew](http://brew.sh).
//! - [install_command]: Shared command runner for package manager install commands.
//! - [link]: Creates a symlink to a file or directory
//! - [ohmyzsh_install]: installs ohmyzsh
pub mod apt;
pub mod brew;
pub mod create;
pub mod exec;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod homebrew_install;
pub mod install_command;
#[cfg(unix)]
pub mod link;
#[cfg(unix)]
pub mod ohmyzsh_install;

pub use filesystem;

#[cfg(unix)]
pub(crate) fn fetch_install_script(
  url: &str,
  installer_name: &str,
) -> Result<std::ffi::OsString, dotfiles_core::error::DotfilesError> {
  use dotfiles_core::error::{DotfilesError, ErrorType, ExecutionFailure};
  use std::ffi::OsString;
  use std::os::unix::ffi::OsStringExt;
  use std::process::Command;

  let output = Command::new("curl")
    .args(["-fsSL", url])
    .output()
    .map_err(|err| {
      DotfilesError::from(
        format!("Couldn't download {installer_name} install script with curl: {err}"),
        ErrorType::ExecutionError(ExecutionFailure::IoError(err)),
      )
    })?;
  if !output.status.success() {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stderr = stderr.trim();
    let detail = if stderr.is_empty() {
      format!("{:?}", output.status)
    } else {
      format!("{:?}: {stderr}", output.status)
    };
    return Err(DotfilesError::from(
      format!("Failed to download {installer_name} install script ({detail})"),
      ErrorType::ExecutionError(ExecutionFailure::ExitStatus(output.status)),
    ));
  }
  Ok(OsString::from_vec(output.stdout))
}
