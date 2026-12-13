use std::process::ExitCode;

use app::AppId;
use cli_core::Mount;
use proc::UninheritedEnv;

use crate::command::Cli;
use crate::dispatch::dispatch;

pub(crate) const APP: AppId = AppId {
	about: "worktree lifecycle for personal repos",
	env_prefix: "DEV_FLOW",
	name: "dev-flow",
	scope: None,
	version: env!("CARGO_PKG_VERSION"),
};

pub(crate) const MOUNT: Mount<'static> = Mount::DEFAULT;

pub fn main_entry() -> ExitCode {
	cli_core::main::<Cli, _>(
		APP,
		UninheritedEnv::NONE,
		&cli_core::THEME,
		&app::DefaultRunSetting,
		|cli, argument_list, option, context| dispatch(&cli, argument_list, option, context),
	)
}
