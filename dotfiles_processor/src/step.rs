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

//! Configuration step parsing, execution, and typed action defaults.

use std::path::{Path, PathBuf};

use dotfiles_actions::apt::{AptAction, AptDefaults};
use dotfiles_actions::brew::{BrewAction, BrewDefaults};
use dotfiles_actions::create::{CreateDefaults, NativeCreateAction};
use dotfiles_actions::exec::{ExecAction, ExecDefaults};
use dotfiles_actions::filesystem::OsFileSystem;
#[cfg(unix)]
use dotfiles_actions::link::{LinkDefaults, NativeLinkAction};

use dotfiles_core::Action;
use dotfiles_core::action::is_running_in_ci;
use dotfiles_core::error::{DotfilesError, ErrorType};
use dotfiles_core::yaml_util::{map_yaml_array, process_yaml_hash_until_first_err};
use log::info;
use strict_yaml_rust::StrictYaml;

use crate::context::{Context, ScriptBuilder, display_relative_path};

/// Typed default settings for all action types within a [`Context`].
#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
pub struct ContextDefaults {
  /// Default settings for `apt` actions.
  pub apt: AptDefaults,
  /// Default settings for `brew` actions.
  pub brew: BrewDefaults,
  /// Default settings for `create` actions.
  pub create: CreateDefaults,
  /// Default settings for `exec` actions.
  pub exec: ExecDefaults,
  /// Default settings for `link` actions.
  #[cfg(unix)]
  pub link: LinkDefaults,
}

impl ContextDefaults {
  /// Merges default overrides from a `defaults` YAML hash into `self`, preserving any inherited
  /// defaults that are not overridden.
  pub fn apply_yaml(&mut self, yaml: &StrictYaml) -> Result<(), DotfilesError> {
    process_yaml_hash_until_first_err(yaml, |action_type, defaults_yaml| {
      match action_type.as_str() {
        "apt" => self.apt.apply_yaml(defaults_yaml),
        "brew" => self.brew.apply_yaml(defaults_yaml),
        "create" => self.create.apply_yaml(defaults_yaml),
        "exec" => self.exec.apply_yaml(defaults_yaml),
        #[cfg(unix)]
        "link" => self.link.apply_yaml(defaults_yaml),
        "subconfig" => process_yaml_hash_until_first_err(defaults_yaml, |setting_name, _| {
          Err(DotfilesError::from(
            format!(
              "Action type `subconfig` could not parse settings, unknown setting: {setting_name}"
            ),
            ErrorType::InconsistentConfigurationError,
          ))
        }),
        _ => Err(unknown_action_type_error(&action_type)),
      }
    })
  }
}

/// A parsed step in a dotfiles configuration file.
pub enum Step {
  /// Installs packages via `apt`.
  Apt(AptAction),
  /// Installs taps, formulae, casks, or Mac App Store apps via Homebrew.
  Brew(BrewAction),
  /// Creates a directory.
  Create(NativeCreateAction),
  /// Executes a shell command.
  Exec(ExecAction),
  /// Creates a symbolic link.
  #[cfg(unix)]
  Link(NativeLinkAction),
  /// Applies a nested configuration file.
  Subconfig(Context),
}

enum StepRef<'a> {
  Action(&'static str, &'a dyn Action),
  Subconfig(&'a Context),
}

impl Step {
  fn as_ref(&self) -> StepRef<'_> {
    match self {
      Step::Apt(action) => StepRef::Action("apt", action),
      Step::Brew(action) => StepRef::Action("brew", action),
      Step::Create(action) => StepRef::Action("create", action),
      Step::Exec(action) => StepRef::Action("exec", action),
      #[cfg(unix)]
      Step::Link(action) => StepRef::Action("link", action),
      Step::Subconfig(subcontext) => StepRef::Subconfig(subcontext),
    }
  }

  /// Executes this step (or all steps inside a nested subconfig).
  pub fn execute(&self) -> Result<(), DotfilesError> {
    match self.as_ref() {
      StepRef::Subconfig(subcontext) => subcontext.run(),
      StepRef::Action(name, action) => {
        if action.skip_in_ci() && is_running_in_ci() {
          info!("Skipping {name} action in CI environment");
          return Ok(());
        }
        action.execute().map_err(|mut err| {
          err.add_message_prefix(format!("Executing {name} action"));
          err
        })
      }
    }
  }

  pub(crate) fn collect_script(
    &self,
    context_dir: &Path,
    builder: &mut ScriptBuilder,
  ) -> Result<(), DotfilesError> {
    match self.as_ref() {
      StepRef::Subconfig(subcontext) => {
        let label = display_relative_path(context_dir, subcontext.file(), "subconfig");
        builder.push_subconfig(label, |b| subcontext.collect_script(b))
      }
      StepRef::Action(name, action) => {
        let commands = action
          .generate_script_with_conditions()
          .map_err(|mut err| {
            err.add_message_prefix(format!("Generating script for {name} action"));
            err
          })?;
        builder.push_action(context_dir, commands)
      }
    }
  }

  pub(crate) fn needs_ci_helper(&self) -> bool {
    match self.as_ref() {
      StepRef::Subconfig(subcontext) => subcontext.needs_ci_helper(),
      StepRef::Action(_, action) => action.skip_in_ci(),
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

  /// Parses a list of steps for the named action type from a `steps` YAML entry.
  pub fn parse_list(
    action_type: &str,
    defaults: &ContextDefaults,
    steps_yaml: &StrictYaml,
    context: &Context,
  ) -> Result<Vec<Step>, DotfilesError> {
    let mut ancestors = Vec::new();
    Self::parse_list_with_ancestors(action_type, defaults, steps_yaml, context, &mut ancestors)
  }

  pub(crate) fn parse_list_with_ancestors(
    action_type: &str,
    defaults: &ContextDefaults,
    steps_yaml: &StrictYaml,
    context: &Context,
    ancestors: &mut Vec<PathBuf>,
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
      "apt" => dotfiles_actions::apt::parse_action_list(&defaults.apt, steps_yaml, current_dir)
        .map(|list| list.into_iter().map(Step::Apt).collect()),
      "brew" => dotfiles_actions::brew::parse_action_list(&defaults.brew, steps_yaml, current_dir)
        .map(|list| list.into_iter().map(Step::Brew).collect()),
      "create" => map_yaml_array(steps_yaml, |yaml_item| {
        dotfiles_actions::create::parse_action::<OsFileSystem>(
          OsFileSystem::default(),
          &defaults.create,
          yaml_item,
          current_dir,
        )
        .map(Step::Create)
      }),
      "exec" => map_yaml_array(steps_yaml, |yaml_item| {
        dotfiles_actions::exec::parse_action(&defaults.exec, yaml_item, current_dir).map(Step::Exec)
      }),
      #[cfg(unix)]
      "link" => map_yaml_array(steps_yaml, |yaml_item| {
        dotfiles_actions::link::parse_action::<OsFileSystem>(
          OsFileSystem::default(),
          &defaults.link,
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
              file_yaml.clone(),
              StrictYaml::String("".into()),
            )
          })
          .and_then(|filename| {
            let mut subcontext = context.subcontext(&PathBuf::from(&filename))?;
            subcontext.parse_file_with_ancestors(ancestors)?;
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
