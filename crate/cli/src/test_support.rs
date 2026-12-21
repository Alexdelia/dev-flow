use std::cell::RefCell;
use std::collections::VecDeque;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use checkout::{Git, GitOutput, GitStep};
use clock::SystemClock;
use exec::bare_run;
use proc::{Program, Real, UninheritedEnv};
use tempfile::TempDir;
use ui::{OutputOption, Stdio, mode};

use crate::direnv::Direnv;
use crate::dispatch::Session;

mod fake_desktop;
pub(crate) use fake_desktop::FakeDesktop;
mod view_support;
pub(crate) use view_support::*;
pub(crate) const SHA: &str = "0123456789abcdef0123456789abcdef01234567";
pub(crate) const NOW_SECOND: i64 = 3_000_000;

#[derive(Debug, Default)]
pub(crate) struct RecordingSpawner {
	pub(crate) call: RefCell<Vec<(PathBuf, PathBuf)>>,
}

pub(crate) struct RealGit;

impl Git for RealGit {
	fn run(&self, step: &GitStep) -> io::Result<GitOutput> {
		let program = Program::new("git", &step.directory)
			.env("GIT_CONFIG_GLOBAL", "/dev/null")
			.env("GIT_CONFIG_SYSTEM", "/dev/null")
			.arg_list([
				"-c",
				"user.name=t",
				"-c",
				"user.email=t@t",
				"-c",
				"init.defaultBranch=main",
			])
			.arg_list(step.argument.iter().map(String::as_str))
			.capture_stdout()
			.capture_stderr_apart();
		let runtime = tokio::runtime::Builder::new_current_thread()
			.enable_all()
			.build()?;
		let runner = Real::new(UninheritedEnv::NONE);
		let clock = SystemClock::start();
		let ended = runtime
			.block_on(bare_run(&runner, &program, &clock))
			.map_err(|error| error.source)?;
		Ok(GitOutput {
			passed: ended.passed(),
			stdout: ended.stdout,
			stderr: ended.stderr_tail.join("\n"),
		})
	}
}

pub(crate) fn real_git(dir: &Path, argument: &[&str]) -> GitOutput {
	RealGit
		.run(&GitStep::new(dir, "git", argument))
		.expect("git")
}

impl worktree::SeedSpawner for RecordingSpawner {
	fn spawn(&self, source: &Path, destination: &Path) -> io::Result<()> {
		self.call
			.borrow_mut()
			.push((source.to_path_buf(), destination.to_path_buf()));
		Ok(())
	}
}

#[derive(Debug, Default)]
pub(crate) struct RecordingDirenv {
	pub(crate) call: RefCell<Vec<PathBuf>>,
	pub(crate) fail: RefCell<bool>,
}

impl Direnv for RecordingDirenv {
	fn allow(&self, directory: &Path) -> io::Result<()> {
		self.call.borrow_mut().push(directory.to_path_buf());
		if *self.fail.borrow() {
			return Err(io::Error::other("direnv allow failed"));
		}
		Ok(())
	}
}

pub(crate) struct Sandbox {
	pub(crate) desktop: FakeDesktop,
	pub(crate) config_path: PathBuf,
	pub(crate) data_home: PathBuf,
	pub(crate) direnv: RecordingDirenv,
	pub(crate) dir: TempDir,
	pub(crate) home: PathBuf,
	pub(crate) runtime_dir: PathBuf,
	pub(crate) git: FakeGit,
	pub(crate) input: RefCell<String>,
	pub(crate) root: PathBuf,
	pub(crate) seed_spawner: RecordingSpawner,
}

impl crate::hook_input::StandardInput for Sandbox {
	fn read(&self) -> io::Result<String> {
		Ok(self.input.borrow().clone())
	}
}

impl Sandbox {
	pub(crate) fn new() -> Self {
		let dir = TempDir::new().expect("temp dir");
		let data_home = dir.path().join("data");
		let root = dir.path().join("p");
		let home = dir.path().join("home");
		let runtime_dir = dir.path().join("run");
		fs::create_dir_all(&data_home).expect("data home");
		fs::create_dir_all(&root).expect("root");
		fs::create_dir_all(&home).expect("home");
		Self {
			config_path: dir.path().join("config/dev-flow/repo-list.json"),
			data_home,
			desktop: FakeDesktop::default(),
			direnv: RecordingDirenv::default(),
			dir,
			git: FakeGit::default(),
			home,
			runtime_dir,
			input: RefCell::new(String::new()),
			root,
			seed_spawner: RecordingSpawner::default(),
		}
	}

	pub(crate) fn write_list(&self, text: &str) {
		let parent = self.config_path.parent().expect("parent");
		fs::create_dir_all(parent).expect("config dir");
		fs::write(&self.config_path, text).expect("repo list");
	}

	pub(crate) fn list(&self, repo: &str, body: &str) {
		self.write_list(&format!(
			r#"{{"version":1,"root":[{{"name":"p","path":"{}","state_root":null,"default":true}}],"repo":{{"{repo}":{body}}}}}"#,
			self.root.display()
		));
	}

	pub(crate) fn bare(&self, repo: &str, branch_list: &[&str]) -> Fixture {
		fixture(&self.root, repo, branch_list)
	}

	pub(crate) fn session<'a>(&'a self, stdio: &'a mut Stdio, cwd: Option<&Path>) -> Session<'a> {
		self.session_with(&self.git, stdio, cwd)
	}

	pub(crate) fn session_with<'a>(
		&'a self,
		git: &'a dyn Git,
		stdio: &'a mut Stdio,
		cwd: Option<&Path>,
	) -> Session<'a> {
		Session {
			config_path: Some(self.config_path.clone()),
			cwd: cwd.map(Path::to_path_buf),
			data_home: Some(self.data_home.clone()),
			runtime_dir: Some(self.runtime_dir.clone()),
			home: Some(self.home.clone()),
			input: self,
			git,
			direnv: &self.direnv,
			desktop: &self.desktop,
			mode: mode(
				&OutputOption::default(),
				stdio.terminal(),
				&ui::UiEnv::default(),
				&view::THEME,
			),
			now_second: NOW_SECOND,
			seed_spawner: &self.seed_spawner,
			stdio,
		}
	}

	pub(crate) fn link_dir(&self, repo: &str) -> PathBuf {
		worktree::default_link_dir(&self.data_home, repo)
	}
}

#[derive(Debug)]
pub(crate) struct Fixture {
	pub(crate) root: PathBuf,
}

impl Fixture {
	pub(crate) fn worktree(&self, branch: &str) -> PathBuf {
		self.root.join(branch.replace('/', "-"))
	}
}

pub(crate) fn fixture(root: &Path, repo: &str, branch_list: &[&str]) -> Fixture {
	let repo_root = root.join(repo);
	let git_dir = repo_root.join(".bare");
	fs::create_dir_all(git_dir.join("worktrees")).expect("worktrees");
	fs::create_dir_all(git_dir.join("objects")).expect("objects");
	fs::write(git_dir.join("HEAD"), "ref: refs/heads/main\n").expect("head");
	fs::write(
		git_dir.join("config"),
		"[core]\n\trepositoryformatversion = 0\n",
	)
	.expect("config");
	fs::write(repo_root.join(".git"), "gitdir: ./.bare\n").expect("git file");
	for branch in branch_list {
		worktree(&git_dir, &repo_root, branch);
	}
	Fixture { root: repo_root }
}

fn worktree(git_dir: &Path, repo_root: &Path, branch: &str) {
	let path = repo_root.join(branch.replace('/', "-"));
	let metadata = git_dir.join("worktrees").join(branch.replace('/', "-"));
	fs::create_dir_all(&path).expect("worktree dir");
	fs::create_dir_all(&metadata).expect("metadata");
	fs::write(
		metadata.join("gitdir"),
		format!("{}/.git\n", path.display()),
	)
	.expect("gitdir");
	fs::write(metadata.join("HEAD"), format!("ref: refs/heads/{branch}\n")).expect("head");
	fs::write(metadata.join("index"), "").expect("index");
	fs::write(
		path.join(".git"),
		format!("gitdir: {}\n", metadata.display()),
	)
	.expect("git file");
	let remote = git_dir.join("refs/remotes/origin").join(branch);
	fs::create_dir_all(remote.parent().expect("remote parent")).expect("remote dir");
	fs::write(remote, format!("{SHA}\n")).expect("remote ref");
}

#[derive(Debug, Default)]
pub(crate) struct FakeGit {
	pub(crate) call: RefCell<Vec<Vec<String>>>,
	pub(crate) flake_nix: RefCell<bool>,
	pub(crate) output: RefCell<VecDeque<GitOutput>>,
	pub(crate) create_worktree: RefCell<bool>,
}

impl FakeGit {
	pub(crate) fn answering(output: Vec<GitOutput>) -> Self {
		Self {
			call: RefCell::new(Vec::new()),
			flake_nix: RefCell::new(false),
			output: RefCell::new(output.into()),
			create_worktree: RefCell::new(false),
		}
	}

	pub(crate) fn passed(stdout: &str) -> GitOutput {
		GitOutput {
			passed: true,
			stderr: String::new(),
			stdout: stdout.to_owned(),
		}
	}

	pub(crate) fn failed(stderr: &str) -> GitOutput {
		GitOutput {
			passed: false,
			stderr: stderr.to_owned(),
			stdout: String::new(),
		}
	}

	pub(crate) fn command_list(&self) -> Vec<Vec<String>> {
		self.call.borrow().clone()
	}
}

impl Git for FakeGit {
	fn run(&self, step: &GitStep) -> io::Result<GitOutput> {
		self.call.borrow_mut().push(step.argument.clone());
		if *self.create_worktree.borrow()
			&& step.argument.first().map(String::as_str) == Some("worktree")
			&& step.argument.get(1).map(String::as_str) == Some("add")
			&& let Some(argument) = step.argument.get(4)
		{
			fs::create_dir_all(argument)?;
			if *self.flake_nix.borrow() {
				fs::write(Path::new(argument).join("flake.nix"), "")?;
			}
		}
		let mut output = self.output.borrow_mut();
		Ok(output.pop_front().unwrap_or_else(|| Self::passed("")))
	}
}
