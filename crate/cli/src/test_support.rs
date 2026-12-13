use std::cell::RefCell;
use std::collections::VecDeque;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use checkout::{Git, GitOutput, GitStep};
use tempfile::TempDir;
use ui::{OutputOption, Stdio, mode};

use crate::dispatch::Session;

pub(crate) const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

pub(crate) struct Sandbox {
	pub(crate) config_path: PathBuf,
	pub(crate) data_home: PathBuf,
	pub(crate) dir: TempDir,
	pub(crate) git: FakeGit,
	pub(crate) root: PathBuf,
}

impl Sandbox {
	pub(crate) fn new() -> Self {
		let dir = TempDir::new().expect("temp dir");
		let data_home = dir.path().join("data");
		let root = dir.path().join("p");
		fs::create_dir_all(&data_home).expect("data home");
		fs::create_dir_all(&root).expect("root");
		Self {
			config_path: dir.path().join("config/dev-flow/repo-list.json"),
			data_home,
			dir,
			git: FakeGit::default(),
			root,
		}
	}

	pub(crate) fn write_list(&self, text: &str) {
		let parent = self.config_path.parent().expect("parent");
		fs::create_dir_all(parent).expect("config dir");
		fs::write(&self.config_path, text).expect("repo list");
	}

	pub(crate) fn list(&self, repo: &str, body: &str) {
		self.write_list(&format!(
			r#"{{"version":1,"root":[{{"path":"{}","state_root":null}}],"repo":{{"{repo}":{body}}}}}"#,
			self.root.display()
		));
	}

	pub(crate) fn bare(&self, repo: &str, branch_list: &[&str]) -> Fixture {
		fixture(&self.root, repo, branch_list)
	}

	pub(crate) fn session<'a>(&'a self, stdio: &'a mut Stdio, cwd: Option<&Path>) -> Session<'a> {
		Session {
			config_path: Some(self.config_path.clone()),
			cwd: cwd.map(Path::to_path_buf),
			data_home: Some(self.data_home.clone()),
			git: &self.git,
			mode: mode(
				&OutputOption::default(),
				stdio.terminal(),
				&ui::UiEnv::default(),
				&ui::THEME,
			),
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
	pub(crate) output: RefCell<VecDeque<GitOutput>>,
}

impl FakeGit {
	pub(crate) fn answering(output: Vec<GitOutput>) -> Self {
		Self {
			call: RefCell::new(Vec::new()),
			output: RefCell::new(output.into()),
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
	fn run(&self, _directory: &Path, step: &GitStep<'_>) -> io::Result<GitOutput> {
		self.call.borrow_mut().push(
			step.argument
				.iter()
				.map(|item| (*item).to_owned())
				.collect(),
		);
		let mut output = self.output.borrow_mut();
		Ok(output.pop_front().unwrap_or_else(|| Self::passed("")))
	}
}
