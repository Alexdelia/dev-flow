mod activity_rename;
mod claude_session;
mod command;
mod commit_command;
mod cwd_file;
mod desktop;
mod direnv;
mod dispatch;
mod hook_command;
mod hook_input;
mod mount;
mod picker;
mod process_limit;
mod process_slow;
mod repo_command;
mod repo_selection;
mod seed_process;
mod session_command;
mod view_command;
mod view_open;
mod worktree_command;
mod worktree_seed;

pub use command::{Cli, command};
pub use mount::main_entry;

#[cfg(test)]
mod cli_test;
#[cfg(test)]
mod commit_command_test;
#[cfg(test)]
mod cwd_file_test;
#[cfg(test)]
mod hook_command_test;
#[cfg(test)]
mod hook_input_test;
#[cfg(test)]
mod picker_test;
#[cfg(test)]
mod process_limit_test;
#[cfg(test)]
mod process_slow_test;
#[cfg(test)]
mod repo_command_test;
#[cfg(test)]
mod repo_selection_test;
#[cfg(test)]
mod session_command_test;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod view_list_test;
#[cfg(test)]
mod view_live_test;
#[cfg(test)]
mod view_non_live_test;
#[cfg(test)]
mod view_pick_board_test;
#[cfg(test)]
mod view_pick_test;
#[cfg(test)]
mod view_root_test;
#[cfg(test)]
mod worktree_command_test;
#[cfg(test)]
mod worktree_seed_test;
