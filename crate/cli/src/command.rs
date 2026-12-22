use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

use crate::repo_command::RepoCommand;
use crate::repo_selection::RepoArg;

#[derive(Debug, Parser)]
#[command(
	name = "dev-flow",
	version,
	about = "worktree lifecycle for personal repos"
)]
pub struct Cli {
	#[command(subcommand)]
	pub(crate) command: Command,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
	#[command(flatten)]
	Core(cli_core::Command),
	#[command(subcommand, about = "worktree lifecycle")]
	Worktree(WorktreeCommand),
	#[command(subcommand, about = "repo checkout on disk")]
	Repo(RepoCommand),
	#[command(subcommand, hide = true)]
	Session(SessionCommand),
	#[command(about = "show waiting sessions and stalled work")]
	View(ViewArgs),
	#[command(about = "commit staged changes as an agent, with the Assisted-by trailer")]
	Commit(CommitArgs),
}

#[derive(Debug, Args)]
pub(crate) struct CommitArgs {
	#[arg(
		short = 'C',
		value_name = "DIR",
		help = "run every git call in DIR, default the current directory"
	)]
	pub(crate) directory: Option<PathBuf>,
	#[arg(
		long,
		help = "replace the last commit's message, staged changes included"
	)]
	pub(crate) amend: bool,
	#[arg(
		long,
		value_name = "ID",
		value_parser = commit::model_id,
		help = "model id for the Assisted-by trailer, detected when missing"
	)]
	pub(crate) model: Option<commit::ModelId>,
	#[arg(
		long,
		value_name = "LEVEL",
		value_parser = commit::effort,
		help = "effort for the Assisted-by trailer, detected when missing"
	)]
	pub(crate) effort: Option<commit::Effort>,
	#[arg(
		value_name = "SUBJECT",
		help = "1 line `type(scope): subject`, ascii, at most 80 chars"
	)]
	pub(crate) subject: String,
}

#[derive(Debug, Args)]
pub(crate) struct ViewArgs {
	#[arg(value_name = "ROOT", help = "root name from the repo list")]
	pub(crate) root: Option<String>,
	#[arg(long, help = "pick a waiting session or stalled branch")]
	pub(crate) pick: bool,
}

#[derive(Debug, Subcommand)]
pub(crate) enum SessionCommand {
	#[command(hide = true)]
	Hook(SessionHookArgs),
}

#[derive(Debug, Args)]
pub(crate) struct SessionHookArgs {
	#[arg(value_name = "EVENT", help = "Claude hook event name")]
	pub(crate) event: String,
}

#[derive(Debug, Subcommand)]
pub(crate) enum WorktreeCommand {
	#[command(about = "check out a branch in a new worktree")]
	Add(AddArgs),
	#[command(about = "remove a worktree and its local branch")]
	Delete(DeleteArgs),
	#[command(about = "go to a worktree, picker without a branch")]
	Jump(JumpArgs),
	#[command(about = "link the declared files into a worktree")]
	Link(LinkArgs),
	#[command(about = "print the directory of a worktree")]
	Path(PathArgs),
	#[command(
		about = "copy the ignored entries of a worktree into another",
		hide = true
	)]
	Seed(SeedArgs),
	#[command(hide = true)]
	Guard(GuardArgs),
}

#[derive(Debug, Args)]
pub(crate) struct AddArgs {
	#[arg(
		value_name = "BRANCH",
		help = "branch to check out, picker when missing"
	)]
	pub(crate) branch: Option<String>,
	#[arg(
		short = 'b',
		long = "new",
		requires = "branch",
		help = "create BRANCH from START, default the repo's default branch"
	)]
	pub(crate) new: bool,
	#[arg(
		value_name = "START",
		requires = "new",
		help = "start of the new branch"
	)]
	pub(crate) start: Option<String>,
	#[arg(
		long,
		value_name = "PATH",
		hide = true,
		help = "file receiving the worktree directory"
	)]
	pub(crate) cwd_file: Option<PathBuf>,
	#[arg(
		long,
		hide = true,
		conflicts_with_all = ["branch", "new", "start", "cwd_file", "repo"],
		help = "read the WorktreeCreate input from stdin"
	)]
	pub(crate) hook: bool,
	#[command(flatten)]
	pub(crate) repo: RepoArg,
}

#[derive(Debug, Args)]
pub(crate) struct DeleteArgs {
	#[arg(
		value_name = "BRANCH",
		help = "branch checked out in the worktree, picker when missing"
	)]
	pub(crate) branch: Option<String>,
	#[arg(
		long,
		help = "delete even with uncommitted changes or commits not on origin"
	)]
	pub(crate) force: bool,
	#[arg(
		long,
		value_name = "PATH",
		hide = true,
		help = "file receiving the worktree directory"
	)]
	pub(crate) cwd_file: Option<PathBuf>,
	#[arg(
		long,
		hide = true,
		conflicts_with_all = ["branch", "force", "cwd_file", "repo"],
		help = "read the WorktreeRemove input from stdin"
	)]
	pub(crate) hook: bool,
	#[command(flatten)]
	pub(crate) repo: RepoArg,
}

#[derive(Debug, Args)]
pub(crate) struct JumpArgs {
	#[arg(
		value_name = "BRANCH",
		help = "branch checked out in the worktree, picker when missing"
	)]
	pub(crate) branch: Option<String>,
	#[arg(
		long,
		value_name = "PATH",
		hide = true,
		help = "file receiving the worktree directory"
	)]
	pub(crate) cwd_file: Option<PathBuf>,
	#[command(flatten)]
	pub(crate) repo: RepoArg,
}

#[derive(Debug, Args)]
pub(crate) struct LinkArgs {
	#[arg(long, help = "link every worktree of the repo")]
	pub(crate) all: bool,
	#[command(flatten)]
	pub(crate) repo: RepoArg,
}

#[derive(Debug, Args)]
pub(crate) struct PathArgs {
	#[arg(value_name = "BRANCH", help = "branch checked out in the worktree")]
	pub(crate) branch: String,
	#[command(flatten)]
	pub(crate) repo: RepoArg,
}

#[derive(Debug, Args)]
pub(crate) struct SeedArgs {
	#[arg(value_name = "SOURCE", help = "worktree to copy from")]
	pub(crate) source: PathBuf,
	#[arg(value_name = "DESTINATION", help = "worktree to copy into")]
	pub(crate) destination: PathBuf,
	#[command(flatten)]
	pub(crate) repo: RepoArg,
}

#[derive(Debug, Args)]
pub(crate) struct GuardArgs {}

#[must_use]
pub fn command() -> clap::Command {
	app::command::<Cli>(crate::mount::APP, app::unaugmented)
}
