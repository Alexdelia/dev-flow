pattern='#!?\[\s*(allow|expect)\s*\(|cfg_attr\([^\]]*\b(allow|expect)\s*\(|coverage\(off\)|cfg\(not\(coverage|cfg_attr\(coverage'
status=0
for file in "$@"; do
	case "${file}" in
	*.rs) ;;
	*) continue ;;
	esac
	rg_status=0
	rg --line-number --with-filename --multiline --encoding utf-8 --regexp "${pattern}" -- "${file}" || rg_status=$?
	if ((rg_status != 1)); then
		status=1
	fi
done
exit "${status}"
