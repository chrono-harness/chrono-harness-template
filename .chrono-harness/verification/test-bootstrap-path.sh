#!/bin/sh
# Exercise the real wrapper with a launcher double. No downloads or tool installation.
set -eu
root=$(pwd -P)
scratch=$root/.chrono-harness/state/preparation
mkdir -p "$scratch"
fixture=$(mktemp -d "$scratch/bootstrap-path.XXXXXXXX")
trap 'rm -rf -- "$fixture"' EXIT
cd "$fixture"
mkdir -p ci verification .chrono-harness/bin commands
ln -s "$root/.chrono-harness/ci/bootstrap.sh" ci/bootstrap.sh
for utility in mktemp mkdir ln cat rm; do
    ln -s "$(command -v "$utility")" "commands/$utility"
done
cat >verification/launch.sh <<'MOCK'
set -eu
test "$*" = 'ci-bootstrap ci/bootstrap.sh'
if [ -n "$DOWNLOAD" ]; then
    printf '%s\n' "$PWD/$DOWNLOAD" >>"$GITHUB_PATH"
fi
printf '%s\n' "$PWD/.chrono-harness/bin" >>"$GITHUB_PATH"
exit "$INSTALL_STATUS"
MOCK

# Each hosted job has its own runner filesystem, but the same absolute runner paths.
export GITHUB_ACTIONS=true GITHUB_EVENT_NAME=workflow_dispatch RUNNER_TEMP="$PWD/runner temp"
export GITHUB_PATH="$PWD/published" INSTALL_STATUS=0 RUST_STATUS=0
mkdir "$RUNNER_TEMP"
cat >fake-mise <<'MOCK'
#!/bin/sh
case "$*" in
    'install rust') printf 'rust\n' >> rust.log; exit "$RUST_STATUS" ;;
    --version) printf 'verified\n' ;;
    *) exit 2 ;;
esac
MOCK
chmod +x fake-mise
ln -s "$PWD/fake-mise" .chrono-harness/bin/verus

run_wrapper() {
    : >"$GITHUB_PATH"
    : >rust.log
    DOWNLOAD=$1 PATH="$PWD/commands" /bin/sh ci/bootstrap.sh
}

for name in template-mise.AAAAAAAA template-mise.BBBBBBBB; do
    mkdir "$name"
    cp fake-mise "$name/mise"
    run_wrapper "$name"
    test "$(cat rust.log)" = rust
    cp "$GITHUB_PATH" "$name/paths"
    IFS= read -r manager <"$GITHUB_PATH"
    test "$("$manager/mise" --version)" = verified
    mv "$RUNNER_TEMP" "$name/runner"
    mkdir "$RUNNER_TEMP"
done
diff -u template-mise.AAAAAAAA/paths template-mise.BBBBBBBB/paths
printf '%s\n' "$RUNNER_TEMP/chrono-verified-mise" "$PWD/.chrono-harness/bin" >expected
cmp expected "$GITHUB_PATH"
for name in template-mise.AAAAAAAA template-mise.BBBBBBBB; do
    test "$(readlink "$name/runner/chrono-verified-mise/mise")" = "$PWD/$name/mise"
done

mv .chrono-harness/bin/verus verus
run_wrapper template-mise.AAAAAAAA
test ! -s rust.log
cmp expected "$GITHUB_PATH"
mv "$RUNNER_TEMP" runner-no-verus
mkdir "$RUNNER_TEMP"
mv verus .chrono-harness/bin/verus

INSTALL_STATUS=23
if run_wrapper template-mise.AAAAAAAA; then exit 1; else test "$?" -eq 23; fi
test ! -s "$GITHUB_PATH"
test ! -s rust.log
INSTALL_STATUS=0
RUST_STATUS=29
if run_wrapper template-mise.AAAAAAAA; then exit 1; else test "$?" -eq 29; fi
test ! -s "$GITHUB_PATH"
test "$(cat rust.log)" = rust
RUST_STATUS=0
if run_wrapper template-mise.BBBBBBBB 2>collision.log; then exit 1; fi
test "$(readlink "$RUNNER_TEMP/chrono-verified-mise/mise")" = "$PWD/template-mise.AAAAAAAA/mise"
test ! -s "$GITHUB_PATH"
test ! -s rust.log
cp fake-mise commands/mise
run_wrapper ''
test "$(cat rust.log)" = rust
printf '%s\n' "$PWD/.chrono-harness/bin" >expected
cmp expected "$GITHUB_PATH"
rm .chrono-harness/bin/verus
run_wrapper ''
test ! -s rust.log
cmp expected "$GITHUB_PATH"
echo 'Verified stable manager and bin paths, existing mise, prerequisite and failure handling.'
