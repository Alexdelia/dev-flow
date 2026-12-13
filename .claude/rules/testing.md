# testing

- test file beside its module: `foo.rs` + `foo_test.rs`, declared `#[cfg(test)] mod foo_test;` in `foo.rs`
- name the behavior: `add_refuses_existing_path`, not `test_add_2`
- no sleeps, no wall clock, no real network: inject the clock, the process and the git fixture
- git fixtures live in a temp dir per test; assert on `git worktree list` output, not on internals
- a regression test names the bug in its name and fails before the fix
