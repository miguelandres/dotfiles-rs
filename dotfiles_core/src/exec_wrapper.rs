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

//! Wraps some logic to run external commands and handle errors

use log::trace;
use std::io::Result as IoResult;
use std::process::{Command, ExitStatus};

use crate::error::{DotfilesError, ErrorType, ExecutionFailure};

/// Executes `cmd` and waits for it to finish.
///
/// If spawning or waiting on the command returns a [`std::io::Error`], `io_error_message` is used
/// to build a [`DotfilesError`].
///
/// If the command exits with a non-success status, `error_while_running_message` is used instead.
pub fn execute_command(
  cmd: &mut Command,
  io_error_message: &str,
  error_while_running_message: &str,
) -> Result<(), DotfilesError> {
  trace!("Spawning command: {cmd:?}");
  handle_exec_error(cmd.status(), io_error_message, error_while_running_message)
}

fn handle_exec_error(
  result: IoResult<ExitStatus>,
  io_error_message: &str,
  error_while_running_message: &str,
) -> Result<(), DotfilesError> {
  result.map_or_else(
    |err| {
      Err(DotfilesError::from(
        format!("{io_error_message}: {err}"),
        ErrorType::ExecutionError(ExecutionFailure::IoError(err)),
      ))
    },
    |status| match status.success() {
      true => Ok(()),
      false => {
        let failure_detail = status.code().map_or_else(
          || format!("{status:?}"),
          |code| format!("error code {code}"),
        );
        Err(DotfilesError::from(
          format!("{error_while_running_message} ({failure_detail})"),
          ErrorType::ExecutionError(ExecutionFailure::ExitStatus(status)),
        ))
      }
    },
  )
}
