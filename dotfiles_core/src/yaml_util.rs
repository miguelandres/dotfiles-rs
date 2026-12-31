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

//! Helper functions to process YAML configuration sources.

use std::{collections::HashSet, path::Path, str::FromStr};

use crate::error::{DotfilesError, ErrorType, fold_until_first_err};
use strict_yaml_rust::{StrictYaml, StrictYamlLoader, strict_yaml::Hash};

/// Strict reader for a string-keyed YAML hash that tracks consumed keys and rejects unknown keys
/// when [`finish`](Self::finish) is called.
pub struct YamlHashReader<'a> {
  hash: &'a Hash,
  seen: HashSet<String>,
}

impl<'a> YamlHashReader<'a> {
  /// Wraps a `StrictYaml::Hash` for strict key-tracked reading.
  ///
  /// # Errors
  /// * [`ErrorType::UnexpectedYamlTypeError`] if `yaml` is not a hash.
  pub fn new(yaml: &'a StrictYaml) -> Result<Self, DotfilesError> {
    if let StrictYaml::Hash(hash) = yaml {
      Ok(Self {
        hash,
        seen: HashSet::new(),
      })
    } else {
      Err(DotfilesError::from_wrong_yaml(
        "Expected a yaml hash, got something else".to_owned(),
        yaml.to_owned(),
        StrictYaml::Hash(Default::default()),
      ))
    }
  }

  fn get(&mut self, key: &str) -> Option<&'a StrictYaml> {
    let value = self.hash.get(&StrictYaml::String(key.into()))?;
    self.seen.insert(key.to_owned());
    Some(value)
  }

  /// Reads a required entry and parses it with `parse`.
  ///
  /// # Errors
  /// * [`ErrorType::IncompleteConfigurationError`] if `key` is missing.
  /// * Any error returned by `parse`.
  pub fn required_value<T, F>(&mut self, key: &str, parse: F) -> Result<T, DotfilesError>
  where
    F: FnOnce(&StrictYaml) -> Result<T, DotfilesError>,
  {
    match self.get(key) {
      Some(value) => parse(value),
      None => Err(DotfilesError::from(
        format!("Hash does not contain key {key}"),
        ErrorType::IncompleteConfigurationError {
          missing_field: key.into(),
        },
      )),
    }
  }

  /// Reads an optional entry and parses it with `parse` when present.
  pub fn optional_value<T, F>(&mut self, key: &str, parse: F) -> Result<Option<T>, DotfilesError>
  where
    F: FnOnce(&StrictYaml) -> Result<T, DotfilesError>,
  {
    self.get(key).map(parse).transpose()
  }

  /// Reads a required string entry.
  pub fn required_string(&mut self, key: &str) -> Result<String, DotfilesError> {
    self.required_value(key, parse_as_string)
  }

  /// Reads an optional string entry.
  pub fn optional_string(&mut self, key: &str) -> Result<Option<String>, DotfilesError> {
    self.optional_value(key, parse_as_string)
  }

  /// Reads an optional boolean entry.
  pub fn optional_bool(&mut self, key: &str) -> Result<Option<bool>, DotfilesError> {
    self.optional_value(key, parse_as_boolean)
  }

  /// Reads an optional boolean entry, falling back to `default` when absent.
  pub fn bool_or(&mut self, key: &str, default: bool) -> Result<bool, DotfilesError> {
    Ok(self.optional_bool(key)?.unwrap_or(default))
  }

  /// Reads an optional string array entry, returning an empty `Vec` when absent.
  pub fn optional_string_array(&mut self, key: &str) -> Result<Vec<String>, DotfilesError> {
    Ok(
      self
        .optional_value(key, parse_as_string_array)?
        .unwrap_or_default(),
    )
  }

  /// Verifies that every key in the underlying YAML hash was consumed.
  ///
  /// # Errors
  /// * [`ErrorType::UnexpectedYamlTypeError`] if the hash contains non-string keys.
  /// * [`ErrorType::InconsistentConfigurationError`] if any key was not read.
  pub fn finish(self, action_type: &str) -> Result<(), DotfilesError> {
    for key in self.hash.keys() {
      let key = parse_as_string(key)?;
      if !self.seen.contains(&key) {
        return Err(DotfilesError::from(
          format!("Action type `{action_type}` could not parse settings, unknown setting: {key}"),
          ErrorType::InconsistentConfigurationError,
        ));
      }
    }
    Ok(())
  }
}

/// Executes `process_function` on each entry in a string-keyed YAML hash, stopping at the first
/// error.
pub fn process_yaml_hash_until_first_err<F>(
  yaml_hash: &StrictYaml,
  mut process_function: F,
) -> Result<(), DotfilesError>
where
  F: FnMut(String, &StrictYaml) -> Result<(), DotfilesError>,
{
  if let StrictYaml::Hash(hash) = yaml_hash {
    hash.into_iter().try_for_each(|(key, value)| {
      parse_as_string(key).and_then(|key| process_function(key, value))
    })
  } else {
    Err(DotfilesError::from_wrong_yaml(
      "Expected a yaml hash, got something else".to_owned(),
      yaml_hash.to_owned(),
      StrictYaml::Hash(Default::default()),
    ))
  }
}

/// Gets the value for `key` in a YAML hash and passes it to `process`.
///
/// # Errors
///
/// * Any error returned by `process`.
/// * [`ErrorType::UnexpectedYamlTypeError`] if `yaml_hash` is not a hash.
/// * [`ErrorType::IncompleteConfigurationError`] if `key` is not present in the hash.
pub fn process_value_from_yaml_hash<T, F>(
  key: &str,
  yaml_hash: &StrictYaml,
  mut process: F,
) -> Result<T, DotfilesError>
where
  F: FnMut(&StrictYaml) -> Result<T, DotfilesError>,
{
  if let StrictYaml::Hash(inner_hash) = yaml_hash {
    match inner_hash.get(&StrictYaml::String(key.into())) {
      Some(yaml) => process(yaml),
      None => Err(DotfilesError::from(
        format!("Hash does not contain key {key}"),
        ErrorType::IncompleteConfigurationError {
          missing_field: key.into(),
        },
      )),
    }
  } else {
    Err(DotfilesError::from_wrong_yaml(
      "process_value_from_yaml_hash expects a hash, but got something else".into(),
      yaml_hash.to_owned(),
      StrictYaml::Hash(Default::default()),
    ))
  }
}

/// Applies `process` to every element of a YAML array, returning the first error encountered.
///
/// # Errors
///
/// * Any error returned by `process`.
/// * [`ErrorType::UnexpectedYamlTypeError`] if `yaml_array` is not an array.
pub fn map_yaml_array<T, F>(yaml_array: &StrictYaml, process: F) -> Result<Vec<T>, DotfilesError>
where
  F: FnMut(&StrictYaml) -> Result<T, DotfilesError>,
{
  if let StrictYaml::Array(inner_vec) = yaml_array {
    inner_vec.iter().map(process).collect()
  } else {
    Err(DotfilesError::from_wrong_yaml(
      "map_yaml_array expects a yaml array, but got something else".into(),
      yaml_array.to_owned(),
      StrictYaml::Array(vec![]),
    ))
  }
}

/// Gets a required boolean setting from a YAML hash.
///
/// # Errors
/// * [`ErrorType::UnexpectedYamlTypeError`] if `yaml` is not a hash or the value is not a boolean.
/// * [`ErrorType::IncompleteConfigurationError`] if `name` is missing.
pub fn get_boolean_from_yaml_hash(name: &str, yaml: &StrictYaml) -> Result<bool, DotfilesError> {
  process_value_from_yaml_hash(name, yaml, parse_as_boolean)
}

/// Gets an optional boolean setting from a YAML hash.
///
/// Returns `Ok(None)` only when `name` is absent from the hash. Type errors (such as a non-boolean
/// value or a non-hash `yaml`) are propagated as `Err`.
pub fn get_optional_boolean_from_yaml_hash(
  name: &str,
  yaml: &StrictYaml,
) -> Result<Option<bool>, DotfilesError> {
  match get_boolean_from_yaml_hash(name, yaml) {
    Ok(value) => Ok(Some(value)),
    Err(err) if err.is_missing_config(name) => Ok(None),
    Err(err) => Err(err),
  }
}

/// Gets a required string setting from a YAML hash.
///
/// # Errors
/// * [`ErrorType::UnexpectedYamlTypeError`] if `yaml` is not a hash or the value is not a string.
/// * [`ErrorType::IncompleteConfigurationError`] if `name` is missing.
pub fn get_string_from_yaml_hash(name: &str, yaml: &StrictYaml) -> Result<String, DotfilesError> {
  process_value_from_yaml_hash(name, yaml, parse_as_string)
}

/// Gets an optional string setting from a YAML hash.
///
/// Returns `Ok(None)` only when `name` is absent from the hash. Type errors (such as a non-string
/// value or a non-hash `yaml`) are propagated as `Err`.
pub fn get_optional_string_from_yaml_hash(
  name: &str,
  yaml: &StrictYaml,
) -> Result<Option<String>, DotfilesError> {
  match get_string_from_yaml_hash(name, yaml) {
    Ok(value) => Ok(Some(value)),
    Err(err) if err.is_missing_config(name) => Ok(None),
    Err(err) => Err(err),
  }
}

/// Gets a required string array setting from a YAML hash.
///
/// # Errors
/// * [`ErrorType::UnexpectedYamlTypeError`] if `yaml` is not a hash, the value is not an array, or
///   any element is not a string.
/// * [`ErrorType::IncompleteConfigurationError`] if `name` is missing.
pub fn get_string_array_from_yaml_hash(
  name: &str,
  yaml: &StrictYaml,
) -> Result<Vec<String>, DotfilesError> {
  process_value_from_yaml_hash(name, yaml, parse_as_string_array)
}

/// Gets an optional string array setting from a YAML hash, returning an empty `Vec` if missing.
///
/// # Errors
/// * [`ErrorType::UnexpectedYamlTypeError`] if `yaml` is not a hash, the value is not an array, or
///   any element is not a string.
pub fn get_optional_string_array_from_yaml_hash(
  name: &str,
  yaml: &StrictYaml,
) -> Result<Vec<String>, DotfilesError> {
  match get_string_array_from_yaml_hash(name, yaml) {
    Ok(values) => Ok(values),
    Err(err) if err.is_missing_config(name) => Ok(vec![]),
    Err(err) => Err(err),
  }
}

/// Parses a `StrictYaml::Array` of strings into a `Vec<String>`.
pub fn parse_as_string_array(yaml: &StrictYaml) -> Result<Vec<String>, DotfilesError> {
  map_yaml_array(yaml, parse_as_string)
}

/// Parses a `StrictYaml` scalar as a `String`.
///
/// # Errors
/// * [`ErrorType::UnexpectedYamlTypeError`] if `yaml_to_parse` is not a string scalar.
pub fn parse_as_string(yaml_to_parse: &StrictYaml) -> Result<String, DotfilesError> {
  match yaml_to_parse {
    StrictYaml::String(s) => Ok(s.to_owned()),
    _ => Err(DotfilesError::from_wrong_yaml(
      "Expected StrictYaml String and got something else".into(),
      yaml_to_parse.clone(),
      StrictYaml::String("".into()),
    )),
  }
}

/// Parses a `StrictYaml` scalar as a `bool`.
///
/// # Errors
/// * [`ErrorType::UnexpectedYamlTypeError`] if `yaml` is not a string containing `"true"` or
///   `"false"`.
pub fn parse_as_boolean(yaml: &StrictYaml) -> Result<bool, DotfilesError> {
  if let StrictYaml::String(b) = yaml {
    FromStr::from_str(b).map_err(|_| {
      DotfilesError::from_wrong_yaml(
        format!("Got a Yaml String that can't be parsed as boolean: `{b}`"),
        yaml.to_owned(),
        StrictYaml::String("true".into()),
      )
    })
  } else {
    Err(DotfilesError::from_wrong_yaml(
      "Expected StrictYaml string containing a boolean and got something else".into(),
      yaml.clone(),
      StrictYaml::String("false".into()),
    ))
  }
}

/// Reads and parses a `StrictYaml` file.
pub fn read_yaml_file(file: &Path) -> Result<Vec<StrictYaml>, DotfilesError> {
  let contents = std::fs::read_to_string(file).map_err(DotfilesError::from_io_error)?;
  StrictYamlLoader::load_from_str(&contents).map_err(|err| {
    DotfilesError::from(
      format!("yaml syntax error in file `{:?}`", file.as_os_str()),
      ErrorType::YamlParseError { scan_error: err },
    )
  })
}

/// Processes each entry of a string-keyed YAML hash with `process_function` and folds the results
/// into `init` using `fold_function`, returning the first error encountered.
///
/// # Errors
///
/// * [`ErrorType::UnexpectedYamlTypeError`] if `yaml` is not a hash or contains non-string keys.
/// * Any error returned by `process_function` or `fold_function`.
pub fn fold_hash_until_first_err<T, P, Processed, F>(
  yaml: &StrictYaml,
  init: Result<T, DotfilesError>,
  mut process_function: P,
  fold_function: F,
) -> Result<T, DotfilesError>
where
  P: FnMut(String, &StrictYaml) -> Result<Processed, DotfilesError>,
  F: FnMut(T, Processed) -> Result<T, DotfilesError>,
{
  if let StrictYaml::Hash(hash) = yaml {
    fold_until_first_err(
      hash,
      init,
      |(yaml_key, yaml_value)| process_function(parse_as_string(yaml_key)?, yaml_value),
      fold_function,
    )
  } else {
    Err(DotfilesError::from_wrong_yaml(
      "Expected StrictYaml Hash, got wrong type".to_owned(),
      yaml.to_owned(),
      StrictYaml::Hash(Default::default()),
    ))
  }
}
