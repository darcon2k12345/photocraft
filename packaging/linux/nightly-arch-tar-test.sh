#!/usr/bin/env bash
# Validate the staged Arch launcher without building or opening Patronus Photo.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
stage="$work/source"
dst="$work/dist"
base=patronusphoto-0.0.1-nightly.1-linux-x86_64
mkdir -p "$stage/bin" "$dst" "$work/extract"

# A local argv/env recorder stands in for the compiled binaries. It never opens a UI.
cat >"$stage/bin/patronusphoto" <<'RECORDER'
#!/bin/sh
printf 'config=<%s>\n' "${PATRONUSPHOTO_CONFIG_DIR:-}"
for arg in "$@"; do
  printf '<%s>\n' "$arg"
done
RECORDER
chmod 755 "$stage/bin/patronusphoto"
cp "$stage/bin/patronusphoto" "$stage/bin/patronusphoto-cli"

bash "$HERE/nightly-arch-tar.sh" "$stage" "$work/stage" "$dst" "$base"
tar -xzf "$dst/$base.tar.gz" -C "$work/extract"
bin="$work/extract/$base/bin"
# Simulate the existing Arch bin-tree copy and public launcher rename.
mkdir -p "$work/installed"
cp -R "$bin" "$work/installed/bin"
bin="$work/installed/bin"
mv "$bin/patronusphoto" "$bin/patronusphoto-nightly"
mv "$bin/patronusphoto-cli" "$bin/patronusphoto-nightly-cli"

[[ ! -e "$stage/bin/.patronusphoto-nightly" ]]
cmp "$stage/bin/patronusphoto" "$bin/.patronusphoto-nightly/patronusphoto"
cmp "$stage/bin/patronusphoto-cli" "$bin/patronusphoto-nightly-cli"
export HOME="$work/home with space"
unset XDG_DATA_HOME PATRONUSPHOTO_CONFIG_DIR
expect() {
  expected="$1"
  shift
  actual=$(PATH="$bin:$PATH" patronusphoto-nightly "$@")
  if [[ "$actual" != "$expected" ]]; then
    printf 'expected:\n%s\nactual:\n%s\n' "$expected" "$actual" >&2
    exit 1
  fi
}
# The launcher names the profile the flavor's way and keeps every argument after the delimiter.
launch() {
  local profile="$1"
  shift
  printf 'config=<>\n<--launch-profile>\n<nightly-v1>\n<--profile-root>\n<%s>\n<-->\n' "$profile"
  for file in "$@"; do printf '<%s>\n' "$file"; done
}
expect "$(launch "$HOME/.local/share/patronusphoto-nightly" 'sample.psd')" sample.psd
export XDG_DATA_HOME="$work/xdg with space"
expect "$(launch "$XDG_DATA_HOME/patronusphoto-nightly" 'photo with spaces.psd' '--other-name.psd')" \
  'photo with spaces.psd' '--other-name.psd'
# A version query answers with the plain argument, so it needs no profile at all.
expect "$(printf 'config=<>\n<--version>\n')" --version
expect "$(printf 'config=<>\n<-V>\n')" -V
# The Launcher's own form is passed through once, never doubled.
expect "$(printf 'config=<>\n<--launch-profile>\n<nightly-v1>\n<--profile-root>\n<%s>\n<--version>\n' "$work/launcher root")" \
  --launch-profile nightly-v1 --profile-root "$work/launcher root" --version
# A PATRONUSPHOTO_CONFIG_DIR from an older wrapper is neither honoured nor rewritten: the profile is the
# launcher's, and the flavor refuses a variable outside it.
PATRONUSPHOTO_CONFIG_DIR="$work/explicit with space" \
  expect "$(launch "$XDG_DATA_HOME/patronusphoto-nightly" 'sample.psd' | sed '1s|.*|config=<'"$work"'/explicit with space>|')" \
  sample.psd

echo "PASS: Arch Nightly handoff starts the flavor's profile and preserves launch arguments"
