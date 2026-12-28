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
use clap::Parser;
use dotfiles_processor::flags::{Command, FlagData};

#[test]
fn verify_cli() {
  use clap::CommandFactory;
  FlagData::command().debug_assert()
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
