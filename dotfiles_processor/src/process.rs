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

//! Top-level CLI command dispatch and execution.

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::str::FromStr;

#[cfg(unix)]
use dotfiles_core::Action;
use dotfiles_core::path::convert_path_to_absolute;
use dotfiles_core::shell::shell_escape;

#[cfg(unix)]
use dotfiles_actions::ohmyzsh_install::OhMyZshInstallAction;

#[cfg(any(target_os = "linux", target_os = "macos"))]
use dotfiles_actions::homebrew_install::HomebrewInstallAction;
use log::info;

use crate::{
  context::{Context, display_relative_path},
  flags::{Command, FlagData, LogLevelFilter},
};

use dotfiles_core::error::DotfilesError;

fn sanitize_cli_path(raw: &str, abs_path: &Path, base_dir: &Path) -> String {
  if !Path::new(raw).is_absolute() {
    return raw.to_owned();
  }
  display_relative_path(base_dir, abs_path, raw)
}

fn format_generate_script_command(
  flag_data: &FlagData,
  file_display: &str,
  output_display: Option<&str>,
) -> String {
  let mut parts = vec!["dotfiles".to_owned()];
  let effective_level = flag_data.effective_log_level();
  if effective_level != LogLevelFilter::Info {
    parts.push("--log-level-filter".to_owned());
    parts.push(effective_level.as_cli_str().to_owned());
  }
  parts.push("generate-script".to_owned());
  parts.push(shell_escape(file_display));
  if let Some(out) = output_display {
    parts.push("-o".to_owned());
    parts.push(shell_escape(out));
  }
  parts.join(" ")
}

/// Dispatches and executes the CLI subcommand specified in `flag_data`.
pub fn process(flag_data: &FlagData) -> Result<(), DotfilesError> {
  match &flag_data.command {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    Command::InstallHomebrew => {
      info!("Installing Homebrew");
      HomebrewInstallAction::new().execute()
    }
    #[cfg(unix)]
    Command::InstallOhMyZsh { skip_chsh } => {
      info!("Installing Oh My Zsh");
      OhMyZshInstallAction::new(skip_chsh.to_owned()).execute()
    }
    Command::ApplyConfig { file, dry_run } => {
      let mut ctx = Context::from_str(file)?;
      ctx.parse_file()?;
      if *dry_run {
        let step_count = ctx.steps().len();
        let step_word = if step_count == 1 { "step" } else { "steps" };
        info!(
          "Dry run: configuration {} is valid ({step_count} {step_word}); skipping execution",
          ctx.file().display(),
        );
      } else {
        ctx.run()?;
      }
      Ok(())
    }
    Command::GenerateScript { file, output } => {
      let mut ctx = Context::from_str(file)?;
      ctx.parse_file()?;

      let (base_dir, output_display): (PathBuf, Option<String>) = match output {
        Some(output_path) => {
          let abs_output = convert_path_to_absolute(Path::new(output_path), None)?;
          let dir = abs_output
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
          let display = sanitize_cli_path(output_path, &abs_output, &dir);
          (dir, Some(display))
        }
        None => {
          let dir = if Path::new(file).is_absolute() {
            ctx
              .file()
              .parent()
              .map(Path::to_path_buf)
              .unwrap_or_else(|| PathBuf::from("."))
          } else {
            std::env::current_dir().map_err(DotfilesError::from_io_error)?
          };
          (dir, None)
        }
      };

      let file_display = sanitize_cli_path(file, ctx.file(), &base_dir);
      let command_str =
        format_generate_script_command(flag_data, &file_display, output_display.as_deref());
      let script = ctx.generate_script_with_options(Some(&base_dir), Some(&command_str))?;

      match output {
        Some(output_path) => {
          std::fs::write(output_path, script).map_err(DotfilesError::from_io_error)?;
          #[cfg(unix)]
          {
            let perms = std::fs::Permissions::from_mode(0o755);
            std::fs::set_permissions(output_path, perms).map_err(DotfilesError::from_io_error)?;
          }
          info!("Generated script written to {}", output_path);
        }
        None => {
          print!("{}", script);
        }
      }
      Ok(())
    }
  }
}
