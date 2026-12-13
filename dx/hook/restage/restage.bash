work_dir=$(mktemp -d)
trap 'rm -r -- "${work_dir}"' EXIT

is_in() {
	local needle=$1 item
	shift
	for item; do
		[[ ${item} == "${needle}" ]] && return 0
	done
	return 1
}

git diff --name-only -z >"${work_dir}/modified_before"

"$@"

git diff --name-only -z >"${work_dir}/modified_after"
git diff --cached --name-only -z >"${work_dir}/staged"
mapfile -d '' modified_before_list <"${work_dir}/modified_before"
mapfile -d '' modified_after_list <"${work_dir}/modified_after"
mapfile -d '' staged_list <"${work_dir}/staged"

restage_list=()
refusal_list=()
for name in "${modified_after_list[@]}"; do
	if is_in "${name}" "${modified_before_list[@]}"; then
		continue
	elif is_in "${name}" "${staged_list[@]}"; then
		restage_list+=("${name}")
	else
		refusal_list+=("${name}: not staged, formatted outside the commit")
	fi
done

if ((${#restage_list[@]})); then
	git add -- "${restage_list[@]}"
fi

if ((${#refusal_list[@]})); then
	printf 'not re-staged: %s\n' "${refusal_list[@]}" >&2
	exit 1
fi
