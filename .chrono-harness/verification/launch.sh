#!/bin/sh
# Launch a verified native tool, including on CI hosts without mise.
. "$(/usr/bin/dirname "$0")/../installer/fetch.sh"
case "$(/usr/bin/uname -sm)" in
    'Linux x86_64') platform=linux-x86_64 ;;
    'Darwin arm64') platform=macos-aarch64 ;;
    *) echo 'Unsupported installation platform.' >&2; exit 1 ;;
esac
asset=$1-$platform
shift
case "$asset" in
    ci-bootstrap-linux-x86_64) digest=75aefcb619047c891e98a909c88b6bccb25d9d53f3bbfb6c4f0507561c2e8b15 ;;
    ci-bootstrap-macos-aarch64) digest=c09ab75d50eef4ff2413df4cae1f739bb89c3f1c9a81e3e8e0f9d3fc3d5ee7ed ;;
    link_observer.abi3.so-linux-x86_64) digest=cbd842c4d267559c6de863a54411940afcd7a6e022f459fa7b84b35ece4b14c5 ;;
    link_observer.abi3.so-macos-aarch64) digest=ca78f105b691a7fba82af36b42b35a6377a347e227444d285f4b34a6a5fcfce4 ;;
    observe-linux-link-linux-x86_64) digest=80470a8661acecd2d03b2312fd9ca996dad72c768b7c94ea73c537b5441687cf ;;
    observe-linux-link-macos-aarch64) digest=a0e823d1f62243d7702a365bba2a6fdb41ad5c6c748ac591bfa3e3db02ecdab8 ;;
    template-host-linux-x86_64) digest=109b5735df89e2ff89f6f614c09e3100707f3a1d56ab31ac50f4a78fceb5b923 ;;
    template-host-macos-aarch64) digest=3cd0b3b46e94bf45328db6ceff11e0289d9de1b5a2ac50c959057876d63f7b80 ;;
    *) echo 'Unknown template tool.' >&2; exit 1 ;;
esac
if [ "$asset" = "link_observer.abi3.so-$platform" ]; then
    # The calling interpreter owns the private directory and imports the extension.
    fetch_release_asset template v0.1.34 "$asset" "$digest" "${1:?missing extension directory}/link_observer.abi3.so"
else
    run_release_tool template v0.1.34 "$asset" "$digest" "$@"
fi
