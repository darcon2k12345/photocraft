#!/bin/sh
# An extracted or integrated nightly AppImage also uses the nightly launch profile.
set -eu
app_dir="$(dirname -- "$(readlink -f -- "$0")")"

nightly_dir() {
  printf '%s/patronusphoto-nightly\n' "${XDG_DATA_HOME:-${HOME:?HOME is required}/.local/share}"
}

run_cli() {
  unset ARGV0 PATRONUSPHOTO_NIGHTLY_APPIMAGE_CLI_DEFAULT
  # Match the nightly distro wrappers and pass explicit overrides through to the CLI.
  if [ "${PATRONUSPHOTO_CONFIG_DIR+x}" != x ]; then
    PATRONUSPHOTO_CONFIG_DIR="$(nightly_dir)"
    export PATRONUSPHOTO_CONFIG_DIR
  fi
  if [ -n "${XDG_DATA_HOME:-${HOME-}}" ] && [ "$PATRONUSPHOTO_CONFIG_DIR" = "$(nightly_dir)" ]; then
    PATRONUSPHOTO_NIGHTLY_APPIMAGE_CLI_DEFAULT="$PATRONUSPHOTO_CONFIG_DIR"
    export PATRONUSPHOTO_NIGHTLY_APPIMAGE_CLI_DEFAULT
  fi
  exec "$app_dir/usr/bin/patronusphoto-cli" "$@"
}

if [ "${1-}" = --cli ]; then
  shift
  run_cli "$@"
fi
case "${ARGV0:-}" in
  patronusphoto-cli | */patronusphoto-cli) run_cli "$@" ;;
esac

case "${1-}" in
  # The Launcher already named the profile. A plain version query uses no profile.
  --launch-profile | --version | -V)
    unset PATRONUSPHOTO_NIGHTLY_APPIMAGE_CLI_DEFAULT
    exec "$app_dir/usr/bin/patronusphoto-nightly-bin" "$@"
    ;;
esac

# The CLI relaunch inherits its settings. Clear the override only when both stages
# select the same default root. The desktop still validates the profile argument.
profile_root="$(nightly_dir)"
if [ "${PATRONUSPHOTO_NIGHTLY_APPIMAGE_CLI_DEFAULT-}" = "$profile_root" ] &&
   [ "${PATRONUSPHOTO_CONFIG_DIR-}" = "$profile_root" ]; then
  unset PATRONUSPHOTO_CONFIG_DIR
fi
unset PATRONUSPHOTO_NIGHTLY_APPIMAGE_CLI_DEFAULT
exec "$app_dir/usr/bin/patronusphoto-nightly-bin" \
  --launch-profile nightly-v1 --profile-root "$profile_root" -- "$@"
