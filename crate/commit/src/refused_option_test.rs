use super::refused_option::refused_option;

fn refused(argument: &str) -> bool {
	refused_option(argument, None)
}

#[test]
fn every_message_option_is_refused_in_its_long_spelling() {
	for argument in [
		"--message",
		"--message=x",
		"--file",
		"--file=msg.txt",
		"--template",
		"--template=t",
		"--reedit-message",
		"--reedit-message=HEAD",
		"--reuse-message",
		"--reuse-message=HEAD",
		"--trailer",
		"--trailer=Co-authored-by: x",
		"--edit",
	] {
		assert!(refused(argument), "{argument}");
	}
}

#[test]
fn any_long_prefix_is_refused() {
	for argument in [
		"--mes", "--mess", "--mess=x", "--templ", "--trai", "--fil", "--edi", "--ree", "--reu",
		"--reuse", "--me", "--me=x", "--m", "--tr", "--e", "--ed",
	] {
		assert!(refused(argument), "{argument}");
	}
	for argument in [
		"--",
		"--fix",
		"--amend",
		"--no-edit",
		"--author",
		"--squash",
	] {
		assert!(!refused(argument), "{argument}");
	}
}

#[test]
fn every_message_option_is_refused_in_its_short_spelling() {
	for argument in [
		"-m",
		"-mtext",
		"-F",
		"-Fmsg.txt",
		"-t",
		"-c",
		"-cHEAD",
		"-C",
		"-CHEAD",
		"-e",
		"-am",
		"-ae",
		"-ve",
		"-aF",
	] {
		assert!(refused(argument), "{argument}");
	}
}

#[test]
fn stuck_value_hides_the_flag_after_it() {
	assert!(!refused("-Smkey"));
	assert!(!refused("-unom"));
	assert!(!refused("-U3m"));
}

#[test]
fn fixup_amend_and_reword_are_refused_in_every_spelling() {
	for argument in [
		"--fixup=amend:HEAD",
		"--fixup=reword:HEAD",
		"--fix=amend:HEAD",
		"--fixu=reword:HEAD",
	] {
		assert!(refused(argument), "{argument}");
	}
	assert!(refused_option("--fixup", Some("amend:HEAD")));
	assert!(refused_option("--fix", Some("reword:HEAD")));
}

#[test]
fn plain_fixup_and_other_options_pass() {
	assert!(!refused_option("--fixup", Some("HEAD")));
	assert!(!refused("--fixup=HEAD"));
	for argument in [
		"--squash",
		"--squash=HEAD",
		"--amend",
		"--no-edit",
		"--no-verify",
		"--author",
		"--author=A <a@b>",
		"-a",
		"-v",
		"-",
		"--",
		"fix: a",
	] {
		assert!(!refused(argument), "{argument}");
	}
}
