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
use clap::{CommandFactory, Parser};
use dotfiles_processor::flags::{Command, FlagData, LogLevelFilter};

#[test]
fn verify_cli() {
  FlagData::command().debug_assert()
}

#[test]
fn parse_log_level_flags() {
  let default_cli = FlagData::try_parse_from(["dotfiles", "apply-config", "config.yaml"]).unwrap();
  assert_eq!(default_cli.effective_log_level(), LogLevelFilter::Info);

  let explicit = FlagData::try_parse_from([
    "dotfiles",
    "--log-level-filter",
    "warn",
    "apply-config",
    "config.yaml",
  ])
  .unwrap();
  assert_eq!(explicit.effective_log_level(), LogLevelFilter::Warn);

  let alias_after_subcommand = FlagData::try_parse_from([
    "dotfiles",
    "apply-config",
    "config.yaml",
    "--log-level",
    "debug",
  ])
  .unwrap();
  assert_eq!(
    alias_after_subcommand.effective_log_level(),
    LogLevelFilter::Debug
  );

  let verbose =
    FlagData::try_parse_from(["dotfiles", "apply-config", "config.yaml", "-v"]).unwrap();
  assert_eq!(verbose.effective_log_level(), LogLevelFilter::Debug);

  let trace = FlagData::try_parse_from(["dotfiles", "apply-config", "config.yaml", "-vv"]).unwrap();
  assert_eq!(trace.effective_log_level(), LogLevelFilter::Trace);

  let quiet = FlagData::try_parse_from(["dotfiles", "-q", "apply-config", "config.yaml"]).unwrap();
  assert_eq!(quiet.effective_log_level(), LogLevelFilter::Error);

  assert!(
    FlagData::try_parse_from(["dotfiles", "-v", "-q", "apply-config", "config.yaml"]).is_err()
  );
  assert!(
    FlagData::try_parse_from([
      "dotfiles",
      "-v",
      "--log-level",
      "info",
      "apply-config",
      "config.yaml"
    ])
    .is_err()
  );
}

#[test]
fn parse_generate_script_flags() {
  let stdout_cli = FlagData::try_parse_from(["dotfiles", "generate-script", "config.yaml"])
    .expect("generate-script without output should parse");
  match stdout_cli.command {
    Command::GenerateScript { file, output } => {
      assert_eq!(file, "config.yaml");
      assert_eq!(output, None);
    }
    _ => panic!("expected GenerateScript command"),
  }

  let output_cli = FlagData::try_parse_from([
    "dotfiles",
    "generate-script",
    "config.yaml",
    "-o",
    "install.sh",
  ])
  .expect("generate-script with -o should parse");
  match output_cli.command {
    Command::GenerateScript { file, output } => {
      assert_eq!(file, "config.yaml");
      assert_eq!(output.as_deref(), Some("install.sh"));
    }
    _ => panic!("expected GenerateScript command"),
  }

  let dry_run_cli =
    FlagData::try_parse_from(["dotfiles", "apply-config", "--dry-run", "config.yaml"])
      .expect("apply-config --dry-run should still parse");
  match dry_run_cli.command {
    Command::ApplyConfig { file, dry_run } => {
      assert_eq!(file, "config.yaml");
      assert!(dry_run);
    }
    _ => panic!("expected ApplyConfig command"),
  }
}
