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

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use clap::Parser;
use dotfiles_processor::{
  flags::{Command, FlagData},
  process,
};
use log::{LevelFilter, debug, error, info};
use simplelog::{ColorChoice, ConfigBuilder, TermLogger, TerminalMode};

fn main() {
  let flag_data = FlagData::parse();
  let log_level: LevelFilter = flag_data.effective_log_level().into();
  let terminal_mode = match &flag_data.command {
    Command::GenerateScript { output: None, .. } => TerminalMode::Stderr,
    _ => TerminalMode::Mixed,
  };

  let mut config_builder = ConfigBuilder::new();
  config_builder.set_thread_level(LevelFilter::Off);
  if log_level >= LevelFilter::Debug {
    let _ = config_builder.set_time_offset_to_local();
    config_builder.set_time_level(LevelFilter::Error);
    config_builder.set_target_level(LevelFilter::Error);
  } else {
    config_builder.set_time_level(LevelFilter::Off);
    config_builder.set_target_level(LevelFilter::Off);
  }
  if log_level >= LevelFilter::Trace {
    config_builder.set_location_level(LevelFilter::Error);
  } else {
    config_builder.set_location_level(LevelFilter::Off);
  }

  TermLogger::init(
    log_level,
    config_builder.build(),
    terminal_mode,
    ColorChoice::Auto,
  )
  .expect("Failed to initialize terminal logger");

  match process::process(&flag_data) {
    Ok(_) => info!("Process completed successfully"),
    Err(err) => {
      error!("{err}");
      debug!("Error debug info: {err:?}");
      std::process::exit(1);
    }
  }
}
