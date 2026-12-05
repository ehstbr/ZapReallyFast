#!/usr/bin/env bash
# Build a Debian package with its own launcher and installation paths.
set -euo pipefail
binary=${1:?Provide the compiled normal executable}
version=${2:?Provide a valid Debian package version}
output=${3:-dist}
[[ -x "$binary" ]] || { echo 'Missing executable' >&2; exit 2; }
dpkg --validate-version "$version"
root=$(mktemp -d)
chmod 755 "$root"
trap 'rm -rf "$root"' EXIT
install -d "$root/DEBIAN" "$output"
install -D -m 755 "$binary" "$root/usr/bin/zapreallyfast"
install -D -m 644 LICENSE "$root/usr/share/licenses/zapreallyfast/LICENSE"
install -D -m 644 README.md "$root/usr/share/doc/zapreallyfast/README.md"
install -D -m 644 THIRD-PARTY-NOTICES.md "$root/usr/share/doc/zapreallyfast/THIRD-PARTY-NOTICES.md"
install -D -m 644 packaging/applications/zapreallyfast.desktop "$root/usr/share/applications/zapreallyfast.desktop"
install -D -m 644 packaging/icons/zapreallyfast.svg "$root/usr/share/icons/hicolor/scalable/apps/zapreallyfast.svg"
install -D -m 644 contrib/omarchy/zapreallyfast.json.tpl "$root/usr/share/zapreallyfast/omarchy/zapreallyfast.json.tpl"
install -D -m 755 contrib/omarchy/zapreallyfast-theme "$root/usr/share/zapreallyfast/omarchy/zapreallyfast-theme"
cat > "$root/DEBIAN/control" <<CONTROL
Package: zapreallyfast
Version: $version
Architecture: amd64
Maintainer: Eduardo Henrique Teixeira <ehstbr@users.noreply.github.com>
Homepage: https://github.com/ehstbr/ZapReallyFast
Section: net
Priority: optional
Depends: libc6 (>= 2.36), libgl1, libegl1, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libwayland-cursor0, libwayland-egl1, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrandr2, libasound2t64 | libasound2, libpipewire-0.3-0t64 | libpipewire-0.3-0, libgcc-s1, libstdc++6
Description: ZapReallyFast native WhatsApp client
 Desktop client for Debian with multiple accounts and an optional unified inbox.
CONTROL
dpkg-deb --root-owner-group --build "$root" "$output/zapreallyfast_${version}_amd64.deb"
