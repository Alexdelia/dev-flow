use std::io;

use app::Exit;

use crate::test_support::{Sandbox, err, out, ran, write_root_list};

#[test]
fn not_live_waits_and_prints_one_frame_with_failed_cells() {
	let sandbox = Sandbox::new();
	write_root_list(
		&sandbox,
		r#","column":["status","remote.ci"]"#,
		r#"{"dev":{"layout":"bare","status_command":["provider"]}}"#,
	);
	let _fixture = sandbox.bare("dev", &["main", "feature/x"]);
	sandbox
		.slow
		.push_status_error(io::Error::other("timed out after 20s"));
	let (exit, captured) = ran(&sandbox, &[], None, None);
	assert_eq!(exit, Exit::Ok, "{}", err(&captured));
	let text = out(&captured);
	assert!(!text.contains('\u{1b}'), "{text:?}");
	assert_eq!(text.matches("dev/feature-x").count(), 1, "{text}");
	assert!(text.contains('!'), "{text}");
	assert!(!text.contains(".."), "{text}");
	let row_index = text.find("dev/feature-x").expect("row");
	let detail_index = text.find("timed out after 20s").expect("detail");
	assert!(row_index < detail_index, "{text}");
	assert_eq!(sandbox.slow.status_call_list().len(), 1);
}
