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

use std::path::{Path, PathBuf};

#[cfg(target_os = "linux")]
use dotfiles_actions::apt::action::AptAction;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use dotfiles_actions::brew::action::BrewAction;
use dotfiles_actions::create::action::NativeCreateAction;
use dotfiles_actions::exec::action::ExecAction;
use dotfiles_actions::filesystem::OsFileSystem;
#[cfg(unix)]
use dotfiles_actions::link::action::NativeLinkAction;

use dotfiles_core::error::{DotfilesError, ErrorType};
use dotfiles_core::path::relative_path;
use dotfiles_core::yaml_util::{map_yaml_array, parse_context_defaults};
use dotfiles_core::{Action, Settings};
use strict_yaml_rust::StrictYaml;

use crate::context::{Context, ScriptBuilder};

/// A parsed step in a dotfiles configuration file.
pub enum Step {
  #[cfg(target_os = "linux")]
  Apt(AptAction),
  #[cfg(any(target_os = "linux", target_os = "macos"))]
  Brew(BrewAction),
  Create(NativeCreateAction),
  Exec(ExecAction),
  #[cfg(unix)]
  Link(NativeLinkAction),
  Subconfig(Context),
}

impl Step {
  fn as_action(&self) -> Option<(&'static str, &dyn Action)> {
    match self {
      #[cfg(target_os = "linux")]
      Step::Apt(action) => Some(("apt", action)),
      #[cfg(any(target_os = "linux", target_os = "macos"))]
      Step::Brew(action) => Some(("brew", action)),
      Step::Create(action) => Some(("create", action)),
      Step::Exec(action) => Some(("exec", action)),
      #[cfg(unix)]
      Step::Link(action) => Some(("link", action)),
      Step::Subconfig(_) => None,
    }
  }

  /// Executes this step (or all steps inside a nested subconfig).
  pub fn execute(&self) -> Result<(), DotfilesError> {
    if let Step::Subconfig(subcontext) = self {
      return subcontext.run();
    }
    let (name, action) = self.as_action().unwrap();
    action.check_conditions_and_execute().map_err(|mut err| {
      err.add_message_prefix(format!("Executing {name} action"));
      err
    })
  }

  pub(crate) fn collect_script(
    &self,
    context_dir: &Path,
    builder: &mut ScriptBuilder,
  ) -> Result<(), DotfilesError> {
    if let Step::Subconfig(subcontext) = self {
      let label = relative_path(context_dir, subcontext.file())
        .and_then(|p| p.to_str().map(ToOwned::to_owned))
        .or_else(|| {
          subcontext
            .file()
            .file_name()
            .and_then(|n| n.to_str())
            .map(ToOwned::to_owned)
        })
        .unwrap_or_else(|| "subconfig".to_owned());
      return builder.push_subconfig(label, |b| subcontext.collect_script(b));
    }

    let (name, action) = self.as_action().unwrap();
    let commands = action
      .generate_script_with_conditions()
      .map_err(|mut err| {
        err.add_message_prefix(format!("Generating script for {name} action"));
        err
      })?;
    builder.push_action(context_dir, commands)
  }

  pub(crate) fn needs_ci_helper(&self) -> bool {
    match self {
      Step::Subconfig(subcontext) => subcontext.needs_ci_helper(),
      _ => self
        .as_action()
        .is_some_and(|(_, action)| action.skip_in_ci()),
    }
  }

  pub(crate) fn needs_resolve_symlink_helper(&self) -> bool {
    match self {
      #[cfg(unix)]
      Step::Link(action) => action.resolve_symlink_target(),
      Step::Subconfig(subcontext) => subcontext.needs_resolve_symlink_helper(),
      _ => false,
    }
  }

  /// Parses default overrides for the named action type from a `defaults` YAML section.
  pub fn parse_defaults(
    action_type: &str,
    defaults_yaml: &StrictYaml,
  ) -> Result<Settings, DotfilesError> {
    let default_settings = match action_type {
      #[cfg(target_os = "linux")]
      "apt" => dotfiles_actions::apt::action::default_settings(),
      #[cfg(any(target_os = "linux", target_os = "macos"))]
      "brew" => dotfiles_actions::brew::action::default_settings(),
      "create" => dotfiles_actions::create::action::default_settings(),
      "exec" => dotfiles_actions::exec::action::default_settings(),
      #[cfg(unix)]
      "link" => dotfiles_actions::link::action::default_settings(),
      "subconfig" => Settings::new(),
      _ => return Err(unknown_action_type_error(action_type)),
    };
    parse_context_defaults(action_type, &default_settings, defaults_yaml)
  }

  /// Parses a list of steps for the named action type from a `steps` YAML entry.
  pub fn parse_list(
    action_type: &str,
    context_settings: &Settings,
    steps_yaml: &StrictYaml,
    context: &Context,
  ) -> Result<Vec<Step>, DotfilesError> {
    let file = context.file();
    let current_dir = file.parent().ok_or_else(|| {
      DotfilesError::from(
        format!(
          "{} doesn't seem to have a parent dir to use as a current directory to parse actions, this makes no sense and should never happen",
          file.display()
        ),
        ErrorType::CoreError,
      )
    })?;

    match action_type {
      #[cfg(target_os = "linux")]
      "apt" => {
        dotfiles_actions::apt::action::parse_action_list(context_settings, steps_yaml, current_dir)
          .map(|list| list.into_iter().map(Step::Apt).collect())
      }
      #[cfg(any(target_os = "linux", target_os = "macos"))]
      "brew" => {
        dotfiles_actions::brew::action::parse_action_list(context_settings, steps_yaml, current_dir)
          .map(|list| list.into_iter().map(Step::Brew).collect())
      }
      "create" => map_yaml_array(steps_yaml, |yaml_item| {
        dotfiles_actions::create::action::parse_action::<OsFileSystem>(
          OsFileSystem::default(),
          context_settings,
          yaml_item,
          current_dir,
        )
        .map(Step::Create)
      }),
      "exec" => map_yaml_array(steps_yaml, |yaml_item| {
        dotfiles_actions::exec::action::parse_action(context_settings, yaml_item, current_dir)
          .map(Step::Exec)
      }),
      #[cfg(unix)]
      "link" => map_yaml_array(steps_yaml, |yaml_item| {
        dotfiles_actions::link::action::parse_action::<OsFileSystem>(
          OsFileSystem::default(),
          context_settings,
          yaml_item,
          current_dir,
        )
        .map(Step::Link)
      }),
      "subconfig" => map_yaml_array(steps_yaml, |file_yaml| {
        file_yaml
          .clone()
          .into_string()
          .ok_or_else(|| {
            DotfilesError::from_wrong_yaml(
              "Subconfig: Expected a file name".to_owned(),
              steps_yaml.clone(),
              StrictYaml::String("".into()),
            )
          })
          .and_then(|filename| {
            let mut subcontext = context.subcontext(&PathBuf::from(&filename))?;
            subcontext.parse_file()?;
            Ok(Step::Subconfig(subcontext))
          })
      }),
      _ => Err(unknown_action_type_error(action_type)),
    }
  }
}

fn unknown_action_type_error(action_type: &str) -> DotfilesError {
  DotfilesError::from(
    format!("Configuration refers to unknown action type `{action_type}`"),
    ErrorType::InconsistentConfigurationError,
  )
}
