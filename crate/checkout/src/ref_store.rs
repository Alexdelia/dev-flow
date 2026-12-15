use std::collections::BTreeSet;
use std::fs::{self, DirEntry};
use std::io;
use std::path::Path;

pub(crate) fn branch_list(bare: &Path, prefix: &str) -> io::Result<Vec<String>> {
	let loose = loose_list(&bare.join(prefix), "");
	let packed = packed_list(&bare.join("packed-refs"), prefix);
	loose.and_then(|loose| packed.map(|packed| merge(loose, packed)))
}

fn merge(loose: Vec<String>, packed: Vec<String>) -> Vec<String> {
	let mut branch_set: BTreeSet<String> = loose.into_iter().chain(packed).collect();
	let _ = branch_set.remove("HEAD");
	branch_set.into_iter().collect()
}

fn loose_list(dir: &Path, name_prefix: &str) -> io::Result<Vec<String>> {
	if !dir.is_dir() {
		return Ok(Vec::new());
	}
	fs::read_dir(dir).and_then(|entry_list| {
		entry_list
			.map(|entry| entry.and_then(|entry| loose_entry(&entry, name_prefix)))
			.collect::<io::Result<Vec<Vec<String>>>>()
			.map(|nested| nested.concat())
	})
}

fn loose_entry(entry: &DirEntry, name_prefix: &str) -> io::Result<Vec<String>> {
	let name = format!("{name_prefix}{}", entry.file_name().to_string_lossy());
	entry.file_type().and_then(|kind| {
		if kind.is_dir() {
			loose_list(&entry.path(), &format!("{name}/"))
		} else if Path::new(&name)
			.extension()
			.is_some_and(|extension| extension == "lock")
		{
			Ok(Vec::new())
		} else {
			Ok(vec![name])
		}
	})
}

fn packed_list(file: &Path, prefix: &str) -> io::Result<Vec<String>> {
	if !file.is_file() {
		return Ok(Vec::new());
	}
	let ref_prefix = format!("{prefix}/");
	fs::read_to_string(file).map(|text| {
		text.lines()
			.filter(|line| !line.starts_with(['#', '^']))
			.filter_map(|line| line.split_once(' '))
			.filter_map(|(_, name)| name.strip_prefix(&ref_prefix))
			.map(str::to_owned)
			.collect()
	})
}
