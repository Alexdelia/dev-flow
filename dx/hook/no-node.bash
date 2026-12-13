node_path='(^|/)(package\.json|package-lock\.json|npm-shrinkwrap\.json|yarn\.lock|pnpm-lock\.yaml|bun\.lockb?|bunfig\.toml|node_modules/.*|[^/]*\.(js|mjs|cjs|jsx))$'
node_word='\b(node(js|Packages|2nix)\w*|\w*[Nn]pm\w*|yarn\w*|corepack\w*|bun(_\w+)?)\b'
status=0
shopt -s nocasematch
for file in "$@"; do
	if [[ ${file} =~ ${node_path} ]]; then
		echo "${file}:1:node file"
		status=1
		continue
	fi
	case "${file}" in
	*.nix) ;;
	*) continue ;;
	esac
	rg_status=0
	rg --line-number --with-filename --encoding utf-8 --regexp "${node_word}" -- "${file}" || rg_status=$?
	if ((rg_status != 1)); then
		status=1
	fi
done
exit "${status}"
