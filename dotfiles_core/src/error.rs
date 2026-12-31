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

//! Module for the error handling classes and enums.

use std::fmt::Formatter;

use getset::Getters;
use std::fmt::Display;
use std::io::Error as IoError;
use std::process::ExitStatus;
use strict_yaml_rust::ScanError;
use strict_yaml_rust::StrictYaml;

/// Executes the `process_function` on each of the items in the `iterable`, and then returns
/// `Ok(())`. It stops execution if any of the process functions returns an Error, and returns said
/// error.
pub fn process_until_first_err<I, F, E>(iterable: I, process_function: F) -> Result<(), E>
where
  I: IntoIterator,
  F: FnMut(I::Item) -> Result<(), E>,
{
  iterable.into_iter().try_for_each(process_function)
}

/// Executes the `process_function` on each of the items in the `iterable`, and folds them using the
/// `fold_function`. Returns the processed and folded items if all the processing and folding was
/// successful, otherwise returns the first error found.
pub fn fold_until_first_err<I, Folded, Processed, F, P, E>(
  iterable: I,
  init: Result<Folded, E>,
  mut process_function: P,
  mut fold_function: F,
) -> Result<Folded, E>
where
  I: IntoIterator,
  F: FnMut(Folded, Processed) -> Result<Folded, E>,
  P: FnMut(I::Item) -> Result<Processed, E>,
{
  let init = init?;
  iterable.into_iter().try_fold(init, |acc, item| {
    let processed = process_function(item)?;
    fold_function(acc, processed)
  })
}

/// A collection of types of errors that may occur while parsing or executing actions
#[derive(Debug)]
pub enum ErrorType {
  /// An error occurred while running a command necessary for executing an action
  ExecutionError {
    /// If the command could not execute for some reason the underlying io Error will be saved
    /// here
    io_error: Option<IoError>,
    /// If the command attempted to execute but failed for some reason, the underlying ExitStatus
    /// will be saved here.
    exit_status: Option<ExitStatus>,
  },
  /// A filesystem error that was encountered while either reading configuration or
  /// executing a filesystem related action
  FileSystemError {
    /// The underlying filesystem error.
    fs_error: std::io::Error,
  },
  /// The configuration file is inconsistent with itself or with that dotfiles supports.
  InconsistentConfigurationError,
  /// The configuration is missing a required field
  IncompleteConfigurationError {
    /// Name of the field missing in the configuration
    missing_field: String,
  },
  /// An error that occurred while parsing the StrictYaml file
  YamlParseError {
    /// The underlying scan error
    scan_error: ScanError,
  },
  /// Received an StrictYaml object of an unexpected type
  UnexpectedYamlTypeError {
    /// What we got instead of the expected type.
    encountered: Box<StrictYaml>,
    /// An example of what we expected.
    expected: Box<StrictYaml>,
  },
  /// An action cannot be executed on the current operating system.
  UnsupportedOsError,
  /// A core logic error for Dotfiles-rs
  CoreError,
}

impl Display for ErrorType {
  fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
    write!(
      f,
      "{}",
      match self {
        ErrorType::ExecutionError {
          io_error: _,
          exit_status: _,
        } => "ExecutionError",
        ErrorType::FileSystemError { fs_error: _ } => "FileSystemError",
        ErrorType::InconsistentConfigurationError => "InconsistentConfigurationError",
        ErrorType::IncompleteConfigurationError { missing_field: _ } =>
          "IncompleteConfigurationError",
        ErrorType::YamlParseError { scan_error: _ } => "YamlParseError",
        ErrorType::UnexpectedYamlTypeError {
          encountered: _,
          expected: _,
        } => "UnexpectedYamlTypeError",
        ErrorType::UnsupportedOsError => "UnsupportedOsError",
        ErrorType::CoreError => "CoreError",
      }
    )
  }
}

/// Creates an [ErrorType::ExecutionError]
pub fn execution_error(io_error: Option<IoError>, exit_status: Option<ExitStatus>) -> ErrorType {
  ErrorType::ExecutionError {
    io_error,
    exit_status,
  }
}

/// Struct that represents an error that happened while parsing or executing actions.
#[derive(Getters, Debug)]
pub struct DotfilesError {
  /// Human-readable error message
  #[getset(get = "pub")]
  message: String,
  /// [Error type](ErrorType)
  #[getset(get = "pub")]
  error_type: ErrorType,
}

impl Display for DotfilesError {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    write!(f, "{}: {}", self.error_type(), self.message())
  }
}

impl std::error::Error for DotfilesError {
  fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
    match &self.error_type {
      ErrorType::ExecutionError {
        io_error: Some(err),
        ..
      } => Some(err),
      ErrorType::FileSystemError { fs_error } => Some(fs_error),
      ErrorType::YamlParseError { scan_error } => Some(scan_error),
      _ => None,
    }
  }
}

impl DotfilesError {
  /// Adds a prefix to the existing message
  pub fn add_message_prefix(&mut self, prefix: String) {
    self.message = format!("{prefix}: {}", self.message,);
  }
  /// returns whether the underlying error is a missing configuration
  pub fn is_missing_config(&self, config_name: &str) -> bool {
    match &self.error_type {
      ErrorType::IncompleteConfigurationError { missing_field } => missing_field == config_name,
      _ => false,
    }
  }

  /// Returns whether the error is a wrong yaml type.
  pub fn is_wrong_yaml(&self) -> bool {
    matches!(
      &self.error_type,
      ErrorType::UnexpectedYamlTypeError {
        encountered: _,
        expected: _,
      }
    )
  }

  /// Returns whether the error is a YAML parse error.
  pub fn is_yaml_parse_error(&self) -> bool {
    matches!(
      &self.error_type,
      ErrorType::YamlParseError { scan_error: _ }
    )
  }

  /// Returns whether the error is an Inconsistent Config.
  pub fn is_inconsistent_config(&self) -> bool {
    matches!(&self.error_type, ErrorType::InconsistentConfigurationError)
  }
  /// Returns whether the error is a Fs error.
  pub fn is_fs_error(&self) -> bool {
    matches!(&self.error_type, ErrorType::FileSystemError { fs_error: _ })
  }
  /// Returns whether the error is an unsupported OS error.
  pub fn is_unsupported_os(&self) -> bool {
    matches!(&self.error_type, ErrorType::UnsupportedOsError)
  }

  /// Creates a new Dotfiles error with the given message and error type
  pub fn from(message: String, error_type: ErrorType) -> Self {
    DotfilesError {
      message,
      error_type,
    }
  }

  /// Creates a new [`DotfilesError`] for an unexpected YAML value type.
  pub fn from_wrong_yaml(
    message: String,
    wrong_yaml: StrictYaml,
    expected_type: StrictYaml,
  ) -> Self {
    DotfilesError {
      message,
      error_type: ErrorType::UnexpectedYamlTypeError {
        encountered: Box::new(wrong_yaml),
        expected: Box::new(expected_type),
      },
    }
  }
  /// Creates a new [`DotfilesError`] wrapping an [`std::io::Error`].
  pub fn from_io_error(io_error: std::io::Error) -> Self {
    DotfilesError {
      message: io_error.to_string(),
      error_type: ErrorType::FileSystemError { fs_error: io_error },
    }
  }
}

#[cfg(test)]
mod tests {
  use super::{DotfilesError, ErrorType, execution_error};
  use std::error::Error;
  use std::io;
  use strict_yaml_rust::StrictYamlLoader;

  #[test]
  fn source_returns_underlying_io_or_scan_error() {
    let fs_err = DotfilesError::from_io_error(io::Error::new(io::ErrorKind::NotFound, "missing"));
    assert_eq!(
      fs_err
        .source()
        .and_then(|e| e.downcast_ref::<io::Error>())
        .map(io::Error::kind),
      Some(io::ErrorKind::NotFound)
    );

    let exec_io_err = DotfilesError::from(
      "spawn failed".to_owned(),
      execution_error(
        Some(io::Error::new(io::ErrorKind::PermissionDenied, "denied")),
        None,
      ),
    );
    assert_eq!(
      exec_io_err
        .source()
        .and_then(|e| e.downcast_ref::<io::Error>())
        .map(io::Error::kind),
      Some(io::ErrorKind::PermissionDenied)
    );

    let scan_error = StrictYamlLoader::load_from_str("'unclosed").unwrap_err();
    let yaml_err = DotfilesError::from(
      "bad yaml".to_owned(),
      ErrorType::YamlParseError { scan_error },
    );
    assert!(
      yaml_err
        .source()
        .and_then(|e| e.downcast_ref::<strict_yaml_rust::ScanError>())
        .is_some()
    );
  }

  #[test]
  fn source_returns_none_when_no_underlying_error() {
    let exec_no_io = DotfilesError::from("exit 1".to_owned(), execution_error(None, None));
    assert!(exec_no_io.source().is_none());

    let core_err = DotfilesError::from("internal".to_owned(), ErrorType::CoreError);
    assert!(core_err.source().is_none());

    let unsupported_err = DotfilesError::from("wrong os".to_owned(), ErrorType::UnsupportedOsError);
    assert!(unsupported_err.source().is_none());
  }
}
