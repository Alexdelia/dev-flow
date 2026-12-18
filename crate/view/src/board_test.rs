use std::fs;
use std::path::{Path, PathBuf};

use repo_list::{Layout, RepoList};
use session::{SessionRecord, SessionStatus};
use tempfile::TempDir;

use crate::board::{Action, Board, SessionEntry};

const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

struct Workspace {
	temp: TempDir,
	p_root: PathBuf,
	state_one: PathBuf,
	state_two: PathBuf,
}

impl Workspace {
	fn new() -> Self {
		let temp = TempDir::new().expect("temp");
		let p_root = temp.path().join("p");
		let state_one = temp.path().join("state-one");
		let state_two = temp.path().join("state-two");
		fs::create_dir_all(&p_root).expect("p root");
		fs::create_dir_all(&state_one).expect("state one");
		fs::create_dir_all(&state_two).expect("state two");
		Self {
			temp,
			p_root,
			state_one,
			state_two,
		}
	}

	fn list(&self) -> RepoList {
		let text = format!(
			r#"{{"version":1,"root":[{{"name":"p","path":"{}","state_root":"{}"}},{{"name":"unused","path":"{}","state_root":"{}"}}],"repo":{{"dev":{{"layout":"bare","default_branch":"main"}},"plain":{{"layout":"plain"}}}}}}"#,
			self.p_root.display(),
			self.state_one.display(),
			self.temp.path().join("unused").display(),
			self.state_two.display()
		);
		RepoList::parse(&text).expect("repo list")
	}

	fn bare_repo(&self, name: &str, branches: &[&str]) -> PathBuf {
		let repo_root = self.p_root.join(name);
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

	fn plain_repo(&self, name: &str, branch: &str) -> PathBuf {
		let repo_root = self.p_root.join(name);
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

fn write_progress(state_root: &Path, repo: &str, slug: &str, body: &str) {
	let folder = state_root.join("repo").join(repo).join("branch").join(slug);
	fs::create_dir_all(&folder).expect("branch folder");
	fs::write(folder.join("progress.md"), body).expect("progress");
}

fn session(id: &str, status: SessionStatus, cwd: &Path, activity: Option<&str>) -> SessionEntry {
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

fn build_board(workspace: &Workspace, sessions: &[SessionEntry]) -> Board {
	let list = workspace.list();
	Board::load(&list, sessions).expect("board")
}

#[test]
fn board_merges_rows_associates_sessions_and_orders_actions() {
	let workspace = Workspace::new();
	let dev = workspace.bare_repo("dev", &["main", "feature/x", "feature/orphan"]);
	let plain = workspace.plain_repo("plain", "feature/plain");
	let state = &workspace.state_one;
	fs::write(
		state.join("goal.md"),
		"## Sub-goal\n\n3. toolkit on cli-core, with more\n",
	)
	.expect("goal");
	write_progress(
		state,
		"dev",
		"feature-x",
		"---\ngoal: 3\nrepo: dev\nbranch: feature/x\nstatus: build\ntask: 1/2\nwait: user\nupdated: 2026-12-10\nnext: link\n---\n",
	);
	write_progress(
		state,
		"dev",
		"only-folder",
		"---\ngoal: 3\nrepo: dev\nstatus: spec\nwait: none\nupdated: 2026-12-09\nnext: plan\n---\n",
	);
	write_progress(
		state,
		"plain",
		"folder-a",
		"---\ngoal: 3\nrepo: plain\nbranch: feature/plain\nstatus: build\nwait: user\nupdated: 2026-12-11\nnext: a\n---\n",
	);
	write_progress(
		state,
		"plain",
		"folder-b",
		"---\ngoal: 3\nrepo: plain\nbranch: feature/plain\nstatus: review\nwait: none\nupdated: 2026-12-08\nnext: b\n---\n",
	);
	fs::create_dir_all(state.join("usage/dev")).expect("usage dir");
	fs::write(
		state.join("usage/dev/orphan.jsonl"),
		"{\"plan\":\"dev/feature-orphan\",\"input_tokens\":5,\"wall_ms\":60000,\"cost_usd\":0}\n",
	)
	.expect("usage");
	let folder_path = state.join("repo/dev/branch/feature-x");
	fs::write(folder_path.join("question.md"), "answer:\n").expect("question");
	fs::create_dir_all(state.join("proposal")).expect("proposal");
	fs::write(state.join("proposal/one.md"), "one").expect("proposal");

	let sessions = vec![
		session(
			"s-working",
			SessionStatus::Working,
			&dev.join("feature-x"),
			Some("dev/feature-x"),
		),
		session(
			"s-wait-row",
			SessionStatus::Waiting,
			&plain,
			Some("plain/folder-a"),
		),
		session(
			"s-wait-default",
			SessionStatus::Waiting,
			&dev.join("main"),
			Some("dev/main"),
		),
		session(
			"s-working-default",
			SessionStatus::Working,
			&dev.join("main"),
			Some("dev/main"),
		),
	];
	let board = build_board(&workspace, &sessions);
	assert_merge_board(&board, &dev, &folder_path);
}

fn assert_merge_board(board: &Board, dev: &Path, folder_path: &Path) {
	assert_eq!(board.proposal_count, 1);
	assert_eq!(board.rows().len(), 5);

	let merged = board
		.rows()
		.iter()
		.find(|row| row.id() == "dev/feature-x")
		.expect("merged");
	assert_eq!(merged.branch, "feature/x");
	assert_eq!(merged.status.as_deref(), Some("build"));
	assert_eq!(merged.goal_name.as_deref(), Some("toolkit on cli-core"));
	assert_eq!(merged.question_count, 1);
	assert_eq!(
		merged.directory.as_deref(),
		Some(dev.join("feature-x").as_path())
	);
	assert_eq!(merged.state_folder.as_deref(), Some(folder_path));
	assert_eq!(merged.sessions.len(), 1);
	assert!(!merged.stalled);

	let orphan = board
		.rows()
		.iter()
		.find(|row| row.id() == "dev/feature-orphan")
		.expect("orphan");
	assert_eq!(orphan.goal, "none");
	assert_eq!(orphan.usage.as_deref(), Some("usage 5 tok  1.0 min"));
	assert_eq!(orphan.status, None);
	assert_eq!(orphan.layout, Some(Layout::Bare));
	assert!(orphan.stalled);

	let folder = board
		.rows()
		.iter()
		.find(|row| row.id() == "dev/only-folder")
		.expect("folder");
	assert_eq!(folder.layout, Some(Layout::Bare));
	assert_eq!(folder.directory, None);
	assert!(folder.stalled);

	for id in ["plain/folder-a", "plain/folder-b"] {
		let row = board
			.rows()
			.iter()
			.find(|row| row.id() == id)
			.expect("plain");
		assert_eq!(row.layout, Some(Layout::Plain));
		assert_eq!(row.sessions.len(), 1);
		assert_eq!(row.sessions[0].id, "s-wait-row");
		assert!(!row.stalled);
	}

	assert_eq!(board.waiting_list.len(), 1);
	assert_eq!(board.waiting_list[0].id, "s-wait-default");
	assert_eq!(board.action_list.len(), 3);
	match &board.action_list[0] {
		Action::Jump { session, branch } => {
			assert_eq!(session.id, "s-wait-row");
			assert_eq!(branch.as_deref(), Some("feature/plain"));
		}
		Action::Open { row } => panic!("expected jump, got open {}", row.id()),
	}
	for action in &board.action_list[1..] {
		match action {
			Action::Open { row } => assert!(row.stalled),
			Action::Jump { session, .. } => panic!("expected open, got jump {}", session.id),
		}
	}
}

#[test]
fn owning_state_root_controls_usage_and_names() {
	let workspace = Workspace::new();
	write_progress(
		&workspace.state_one,
		"other",
		"slug",
		"---\ngoal: 9\nrepo: other\nstatus: build\nwait: none\nupdated: 2026-12-01\n---\n",
	);
	write_progress(
		&workspace.state_two,
		"other",
		"slug",
		"---\ngoal: 9\nrepo: other\nstatus: build\nwait: none\nupdated: 2026-12-01\n---\n",
	);
	for (state, plan, tokens) in [
		(&workspace.state_one, "other/slug", 1),
		(&workspace.state_two, "other/slug", 2),
	] {
		fs::create_dir_all(state.join("usage/other")).expect("usage dir");
		fs::write(
			state.join("usage/other/file.jsonl"),
			format!(
				"{{\"plan\":\"{plan}\",\"input_tokens\":{tokens},\"wall_ms\":0,\"cost_usd\":0}}\n"
			),
		)
		.expect("usage");
	}
	fs::write(
		workspace.state_one.join("goal.md"),
		"## Sub-goal\n\n9. first name\n",
	)
	.expect("goal one");
	fs::write(
		workspace.state_two.join("goal.md"),
		"## Sub-goal\n\n9. second name\n",
	)
	.expect("goal two");
	fs::create_dir_all(workspace.state_one.join("proposal")).expect("proposal one");
	fs::write(workspace.state_one.join("proposal/a.md"), "a").expect("a");
	fs::create_dir_all(workspace.state_two.join("proposal")).expect("proposal two");
	fs::write(workspace.state_two.join("proposal/b.md"), "b").expect("b");
	fs::write(workspace.state_two.join("proposal/c.md"), "c").expect("c");

	let board = build_board(&workspace, &[]);
	assert_eq!(board.proposal_count, 3);
	assert_eq!(board.rows().len(), 2);
	let usage: Vec<String> = board
		.rows()
		.iter()
		.filter_map(|row| row.usage.clone())
		.collect();
	assert_eq!(usage, ["usage 1 tok  0.0 min", "usage 2 tok  0.0 min"]);
	let names: Vec<Option<&str>> = board
		.rows()
		.iter()
		.map(|row| row.goal_name.as_deref())
		.collect();
	assert_eq!(names, [Some("first name"), Some("second name")]);
}

#[test]
fn empty_list_and_sessions_yield_empty_board() {
	let workspace = Workspace::new();
	let board = build_board(&workspace, &[]);
	assert_eq!(board.rows().len(), 0);
	assert_eq!(board.actions().len(), 0);
	assert_eq!(board.proposal_count, 0);
}
