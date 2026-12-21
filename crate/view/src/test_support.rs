use std::collections::VecDeque;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use checkout::{Git, GitOutput, GitStep};
use repo_list::RepoList;
use session::{SessionRecord, SessionStatus};
use tempfile::TempDir;

use crate::board::{Board, SessionEntry};
use crate::fetch::fetch_slow;
use crate::root::{root_named, roots};
use crate::slow_runner::{SlowRunner, StatusOutput};

pub(crate) const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

pub(crate) struct Workspace {
	pub(crate) temp: TempDir,
	pub(crate) p_root: PathBuf,
	pub(crate) unused_root: PathBuf,
	pub(crate) state_one: PathBuf,
	pub(crate) state_two: PathBuf,
}

impl Workspace {
	pub(crate) fn new() -> Self {
		let temp = TempDir::new().expect("temp");
		let p_root = temp.path().join("p");
		let unused_root = temp.path().join("unused");
		let state_one = temp.path().join("state-one");
		let state_two = temp.path().join("state-two");
		fs::create_dir_all(&p_root).expect("p root");
		fs::create_dir_all(&unused_root).expect("unused root");
		fs::create_dir_all(&state_one).expect("state one");
		fs::create_dir_all(&state_two).expect("state two");
		Self {
			temp,
			p_root,
			unused_root,
			state_one,
			state_two,
		}
	}

	pub(crate) fn list(&self) -> RepoList {
		let text = format!(
			r#"{{"version":1,"root":[{{"name":"p","path":"{}","state_root":"{}","default":true}},{{"name":"unused","path":"{}","state_root":"{}"}}],"repo":{{"dev":{{"layout":"bare","default_branch":"main"}},"plain":{{"layout":"plain"}}}}}}"#,
			self.p_root.display(),
			self.state_one.display(),
			self.unused_root.display(),
			self.state_two.display()
		);
		RepoList::parse(&text).expect("repo list")
	}

	pub(crate) fn bare_repo(&self, name: &str, branches: &[&str]) -> PathBuf {
		Self::bare_repo_in(&self.p_root, name, branches)
	}

	pub(crate) fn bare_repo_in(root: &Path, name: &str, branches: &[&str]) -> PathBuf {
		let repo_root = root.join(name);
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
		for branch in branches {
			add_worktree(&git_dir, &repo_root, branch);
		}
		repo_root
	}

	pub(crate) fn plain_repo(&self, name: &str, branch: &str) -> PathBuf {
		Self::plain_repo_in(&self.p_root, name, branch)
	}

	pub(crate) fn plain_repo_in(root: &Path, name: &str, branch: &str) -> PathBuf {
		let repo_root = root.join(name);
		let git_dir = repo_root.join(".git");
		fs::create_dir_all(&git_dir).expect("plain git");
		fs::write(git_dir.join("HEAD"), format!("ref: refs/heads/{branch}\n")).expect("head");
		repo_root
	}
}

fn add_worktree(git_dir: &Path, repo_root: &Path, branch: &str) {
	let name = branch.replace('/', "-");
	let path = repo_root.join(&name);
	let metadata = git_dir.join("worktrees").join(&name);
	fs::create_dir_all(&path).expect("worktree");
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

pub(crate) fn write_progress(state_root: &Path, repo: &str, slug: &str, body: &str) {
	let folder = state_root.join("repo").join(repo).join("branch").join(slug);
	fs::create_dir_all(&folder).expect("branch folder");
	fs::write(folder.join("progress.md"), body).expect("progress");
}

pub(crate) fn session(
	id: &str,
	status: SessionStatus,
	cwd: &Path,
	activity: Option<&str>,
) -> SessionEntry {
	SessionEntry {
		id: id.to_owned(),
		record: SessionRecord {
			cwd: cwd.to_path_buf(),
			status,
			time: 10,
			activity: activity.map(str::to_owned),
		},
	}
}

pub(crate) struct FakeSlow {
	pub(crate) git_call_list: Mutex<Vec<Vec<String>>>,
	pub(crate) status_call_list: Mutex<Vec<(Vec<String>, String, u64)>>,
	git_output_list: Mutex<VecDeque<GitOutput>>,
	status_output_list: Mutex<VecDeque<io::Result<StatusOutput>>>,
}

impl Default for FakeSlow {
	fn default() -> Self {
		Self {
			git_call_list: Mutex::new(Vec::new()),
			status_call_list: Mutex::new(Vec::new()),
			git_output_list: Mutex::new(VecDeque::new()),
			status_output_list: Mutex::new(VecDeque::new()),
		}
	}
}

impl Git for FakeSlow {
	fn run(&self, step: &GitStep) -> io::Result<GitOutput> {
		self.git_call_list
			.lock()
			.expect("lock")
			.push(step.argument.clone());
		let output = self
			.git_output_list
			.lock()
			.expect("lock")
			.pop_front()
			.unwrap_or_default();
		Ok(output)
	}
}

impl SlowRunner for FakeSlow {
	fn run_status(
		&self,
		argv: &[String],
		cwd: &Path,
		timeout_second: u64,
	) -> io::Result<StatusOutput> {
		self.status_call_list.lock().expect("lock").push((
			argv.to_vec(),
			cwd.display().to_string(),
			timeout_second,
		));
		let output = self.status_output_list.lock().expect("lock").pop_front();
		match output {
			Some(output) => output,
			None => Ok(StatusOutput::default()),
		}
	}
}

pub(crate) fn load_board(
	list: &RepoList,
	root_name: &str,
	sessions: &[SessionEntry],
	slow: &dyn SlowRunner,
) -> Board {
	let offered = roots(list);
	let root = root_named(&offered, root_name).expect("root");
	let mut board = Board::load(list, root, sessions).expect("board");
	fetch_slow(list, root, &mut board, slow, &mut |_board| {});
	board
}

pub(crate) fn board_for(
	workspace: &Workspace,
	root_name: &str,
	sessions: &[SessionEntry],
) -> Board {
	let list = workspace.list();
	let slow = FakeSlow::default();
	load_board(&list, root_name, sessions, &slow)
}
