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

use dotfiles_core::{error::DotfilesError, yaml_util::*};
use strict_yaml_rust::{StrictYaml, StrictYamlLoader};

#[test]
fn parse_boolean_succeeds_and_rejects_invalid_values() -> Result<(), DotfilesError> {
  assert!(parse_as_boolean(&StrictYaml::String("true".into()))?);
  assert!(!parse_as_boolean(&StrictYaml::String("false".into()))?);
  assert!(
    parse_as_boolean(&StrictYaml::String("not_a_bool".into()))
      .unwrap_err()
      .is_wrong_yaml()
  );
  assert!(
    parse_as_boolean(&StrictYaml::Array(vec![]))
      .unwrap_err()
      .is_wrong_yaml()
  );
  Ok(())
}

#[test]
fn parse_string_succeeds_and_rejects_non_string() -> Result<(), DotfilesError> {
  assert_eq!(
    parse_as_string(&StrictYaml::String("hello".into()))?,
    "hello"
  );
  assert!(
    parse_as_string(&StrictYaml::Array(vec![]))
      .unwrap_err()
      .is_wrong_yaml()
  );
  Ok(())
}

#[test]
fn optional_boolean_returns_none_when_missing_and_errors_on_wrong_type() -> Result<(), DotfilesError>
{
  let docs = StrictYamlLoader::load_from_str(
    "\
valid: true
invalid: banana
not_scalar:
  - a
",
  )
  .unwrap();
  let hash = &docs[0];

  assert_eq!(
    get_optional_boolean_from_yaml_hash("valid", hash)?,
    Some(true)
  );
  assert_eq!(get_optional_boolean_from_yaml_hash("missing", hash)?, None);
  assert!(
    get_optional_boolean_from_yaml_hash("invalid", hash)
      .unwrap_err()
      .is_wrong_yaml()
  );
  assert!(
    get_optional_boolean_from_yaml_hash("not_scalar", hash)
      .unwrap_err()
      .is_wrong_yaml()
  );
  assert!(
    get_optional_boolean_from_yaml_hash("valid", &StrictYaml::String("x".into()))
      .unwrap_err()
      .is_wrong_yaml()
  );
  Ok(())
}

#[test]
fn optional_string_returns_none_when_missing_and_errors_on_wrong_type() -> Result<(), DotfilesError>
{
  let docs = StrictYamlLoader::load_from_str(
    "\
valid: hello
not_scalar:
  - a
",
  )
  .unwrap();
  let hash = &docs[0];

  assert_eq!(
    get_optional_string_from_yaml_hash("valid", hash)?,
    Some("hello".to_owned())
  );
  assert_eq!(get_optional_string_from_yaml_hash("missing", hash)?, None);
  assert!(
    get_optional_string_from_yaml_hash("not_scalar", hash)
      .unwrap_err()
      .is_wrong_yaml()
  );
  Ok(())
}

#[test]
fn yaml_hash_reader_reads_typed_fields_and_rejects_unknown_keys() -> Result<(), DotfilesError> {
  let docs = StrictYamlLoader::load_from_str(
    "\
name: hello
flag: true
items:
  - one
  - two
extra: oops
",
  )
  .unwrap();

  let mut reader = YamlHashReader::new(&docs[0])?;
  assert_eq!(reader.required_string("name")?, "hello");
  assert!(reader.bool_or("flag", false)?);
  assert!(!reader.bool_or("missing_flag", false)?);
  assert_eq!(reader.optional_string("missing_str")?, None);
  assert_eq!(
    reader.optional_string_array("items")?,
    vec!["one".to_owned(), "two".to_owned()]
  );
  assert!(reader.optional_string_array("missing_items")?.is_empty());

  let err = reader.finish("demo").unwrap_err();
  assert!(err.is_inconsistent_config());
  assert!(err.message().contains("demo"));
  assert!(err.message().contains("extra"));

  let mut ok_reader = YamlHashReader::new(&docs[0])?;
  assert_eq!(ok_reader.required_string("name")?, "hello");
  assert_eq!(ok_reader.optional_bool("flag")?, Some(true));
  assert_eq!(ok_reader.optional_string_array("items")?.len(), 2);
  assert_eq!(ok_reader.optional_string("extra")?, Some("oops".to_owned()));
  ok_reader.finish("demo")?;

  let mut missing_reader = YamlHashReader::new(&docs[0])?;
  assert!(
    missing_reader
      .required_string("absent")
      .unwrap_err()
      .is_missing_config("absent")
  );

  assert!(
    YamlHashReader::new(&StrictYaml::String("x".into()))
      .err()
      .unwrap()
      .is_wrong_yaml()
  );
  Ok(())
}
