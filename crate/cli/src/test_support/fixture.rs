use std::fs;
use std::path::{Path, PathBuf};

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
	fs::write(remote, format!("{}\n", super::SHA)).expect("remote ref");
}
