use std::fs;
use std::path::Path;

use tempfile::TempDir;

use crate::load::{LoadError, load};

const VALID: &str = r#"{"version": 1, "root": [], "repo": {}}"#;

fn write(dir: &TempDir, body: &str) -> std::path::PathBuf {
	let path: std::path::PathBuf = dir.path().join("repo-list.json");
	fs::write(&path, body).expect("write list");
	path
}

#[test]
fn missing_file_names_the_path() {
	let dir = TempDir::new().expect("temp dir");
	let path: &Path = &dir.path().join("repo-list.json");
	let error = load(path).expect_err("missing file");
	assert!(matches!(error, LoadError::Missing(_)));
	assert!(error.reason().contains("repo-list.json"));
}

#[test]
fn valid_file_loads() {
	let dir = TempDir::new().expect("temp dir");
	let path = write(&dir, VALID);
	assert_eq!(load(&path).expect("valid list").version, 1);
}

#[test]
fn broken_file_names_the_parse_error() {
	let dir = TempDir::new().expect("temp dir");
	let path = write(&dir, "{");
	let error = load(&path).expect_err("broken file");
	assert!(matches!(error, LoadError::Parse(_, _)));
}

#[test]
fn version_error_names_the_rebuild() {
	let dir = TempDir::new().expect("temp dir");
	let path = write(&dir, r#"{"version": 9, "root": [], "repo": {}}"#);
	assert!(
		load(&path)
			.expect_err("version")
			.reason()
			.contains("rebuild")
	);
}

#[test]
fn directory_in_place_of_file_is_an_io_error() {
	let dir = TempDir::new().expect("temp dir");
	let path = dir.path().join("repo-list.json");
	fs::create_dir(&path).expect("dir");
	let error = load(&path).expect_err("directory");
	assert!(matches!(error, LoadError::Io(_, _)));
}
