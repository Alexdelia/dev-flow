line_start='^[0-9]+:'
marker='\s*(?:TODO|FIXME):'
c_line_tail='(?!.*(?<!\S)(?://|/\*))'
c_block_tail='(?!(?:(?!\*/).)*(?<!\S)(?://|/\*))(?!(?:(?!\*/).)*\*/.*(?://|/\*))'
hash_tail='(?!(?:#\d|[^#\n])*+#)'
nix_tail="${hash_tail}(?!.*(?<!\\S)/\\*)"

typescript_string='"(?:[^"\\\n]|\\.)*"|\x27(?:[^\x27\\\n]|\\.)*\x27|\x60(?:[^\x60\\\n]|\\.|\$\{[^}\n]*\})*\x60'
typescript_regex_literal='(?:^|[(,=:\[!&|?{};+\-*%<>]|\b(?:return|case|throw|await|else|typeof|void|delete|in|of|yield))\s*/(?:[^/*\\\n\[]|\\.|\[(?:[^\]\\\n]|\\.)*\])(?:[^/\\\n\[]|\\.|\[(?:[^\]\\\n]|\\.)*\])*/'
typescript_outside="(?:[^\"\\x27\\x60\\n/\\\\]|\\\\.|/(?![/*])|${typescript_string}|${typescript_regex_literal})*"
typescript_code="(?:[^\"\\x27\\x60\\n/\\\\]|\\\\.|/(?![/*])|${typescript_string})*"
typescript_exempt="${line_start}${typescript_code}//${marker}${c_line_tail}|${line_start}${typescript_code}/\\*${marker}${c_block_tail}"

check_typescript() {
	check_comment "$1" "${typescript_exempt}" --pcre2 --regexp "^${typescript_outside}(//|/\\*)"
}

rust_outside='(?:[^"\x27\nr]|r[^"#\x27\n]|r#+[^"#\n]|"(?:[^"\\\n]|\\.)*"|r"[^"\n]*"|r#+"[^\n]*?"#+|\x27(?:[^\x27\\\n]|\\.)*\x27|\x27\w+)*r?'
rust_code='(?:[^"\x27\nr/]|/(?![/*])|r(?!#*")|"(?:[^"\\\n]|\\.)*"|r(?<hash>#*)"[^\n]*?"\k<hash>|\x27(?:[^\x27\\\n]|\\.)*\x27|\x27\w+)*'
rust_exempt="(?J)${line_start}${rust_code}//[/!]?${marker}${c_line_tail}|${line_start}${rust_code}/\\*${marker}${c_block_tail}"

check_rust() {
	check_comment "$1" "${rust_exempt}" --regexp "^(\\s*|${rust_outside}\\s)(//[/!]?|/\\*)|^${rust_outside}/\\*"
}

hash_outside='(?:[^"\x27\n]|\\.|"(?:[^"\\\n]|\\.)*"|\x27[^\x27\n]*\x27|\x27(?:[^\x27\\\n]|\\.)*\x27)*'
hash_code='(?:[^"\x27\n#\\]|\\.|"(?:[^"\\\n]|\\.)*"|\x27[^\x27\n]*\x27)*'
nix_code='(?:[^"\x27\n#/\\]|\\.|/(?!\*)|"(?:[^"\\\n]|\\.)*"|\x27[^\x27\n]*\x27)*'

check_hash() {
	check_comment "$1" "${line_start}${hash_code}#${marker}${hash_tail}" --regexp "^(\\s*|${hash_outside}\\s)#"
}

check_nix() {
	check_comment "$1" "${line_start}${nix_code}(?:#|/\\*)${marker}${nix_tail}" --regexp "^(\\s*|${hash_outside}\\s)(#|/\\*)|^${hash_outside}[(\\[{=;:,]/\\*"
}

python_code='(?:[^"\x27\n#\\]|\\.|"(?:[^"\\\n]|\\.)*"|\x27(?:[^\x27\\\n]|\\.)*\x27)*'
python_string='(?:"""(?:[^"\\]|\\[\s\S]|"(?!""))*+"""|\x27\x27\x27(?:[^\x27\\]|\\[\s\S]|\x27(?!\x27\x27))*+\x27\x27\x27|"(?:[^"\\\n]|\\[\s\S])*+"|\x27(?:[^\x27\\\n]|\\[\s\S])*+\x27)'
python_inner="(?>${python_string}|#[^\\n]*|(?&group)|[^()\\[\\]{}])*+"
python_group="(?<group>\\(${python_inner}\\)|\\[${python_inner}\\]|\\{${python_inner}\\})"
python_comment="\\G(?>${python_string}|[^#])*+\\K#[^\\n]*"
python_docstring="\\G(?>${python_string}|#[^\\n]*|\\\\\\r?\\n|${python_group}|[\\s\\S])*?(?:\\A|\\r?\\n)\\K[ \\t]*[rRuUbBfF]{0,2}${python_string}[ \\t]*(?=#|;|\\r?\\n|\\z)"

check_python() {
	check_comment "$1" "${line_start}${python_code}#${marker}${hash_tail}" --multiline --pcre2 --regexp "${python_comment}"
	check_every "$1" --multiline --pcre2 --regexp "${python_docstring}"
}

shebang='^1:#!/'
bare_link='^[0-9]+:\s*(//[/!]?|#)\s*<?https?://\S+>?\s*$'
status=0

search() {
	local file=$1
	shift
	rg --line-number --no-filename --encoding utf-8 "$@" -- "${file}"
}

report() {
	local file=$1 finding_text=$2
	if [[ -z ${finding_text} ]]; then
		return
	fi
	while IFS= read -r finding; do
		echo "${file}:${finding}"
	done <<<"${finding_text}"
	status=1
}

check_comment() {
	local file=$1 exempt=$2
	shift 2
	local match_text rg_status=0 finding_text
	match_text=$(search "${file}" "$@") || rg_status=$?
	if ((rg_status > 1)); then
		status=1
	fi
	if ((rg_status != 0)); then
		return
	fi
	local filter_status=0
	finding_text=$(rg --invert-match --pcre2 --regexp "${shebang}" --regexp "${bare_link}" --regexp "${exempt}" <<<"${match_text}") || filter_status=$?
	if ((filter_status > 1)); then
		status=1
	fi
	report "${file}" "${finding_text}"
}

check_every() {
	local file=$1 finding_text rg_status=0
	shift
	finding_text=$(search "${file}" "$@") || rg_status=$?
	if ((rg_status > 1)); then
		status=1
	fi
	report "${file}" "${finding_text}"
}

for file in "$@"; do
	case "${file}" in
	*.rs) check_rust "${file}" ;;
	*.ts | *.tsx) check_typescript "${file}" ;;
	*.nix) check_nix "${file}" ;;
	*.sh | *.bash | *.toml | *.yml | *.yaml) check_hash "${file}" ;;
	*.py) check_python "${file}" ;;
	*) ;;
	esac
done
exit "${status}"
