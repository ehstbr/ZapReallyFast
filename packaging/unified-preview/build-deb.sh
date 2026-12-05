#!/usr/bin/env bash
# Use a distinct Debian package name while retaining compatible installed paths.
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
install -D -m 755 "$binary" "$root/usr/bin/zapfast"
install -D -m 644 LICENSE "$root/usr/share/licenses/zapfast/LICENSE"
install -D -m 644 README.md "$root/usr/share/doc/zapfast/README.md"
install -D -m 644 THIRD-PARTY-NOTICES.md "$root/usr/share/doc/zapfast/THIRD-PARTY-NOTICES.md"
install -D -m 644 packaging/applications/zapfast.desktop "$root/usr/share/applications/zapfast.desktop"
install -D -m 644 packaging/icons/zapfast.svg "$root/usr/share/icons/hicolor/scalable/apps/zapfast.svg"
install -D -m 644 contrib/omarchy/zapfast.json.tpl "$root/usr/share/zapfast/omarchy/zapfast.json.tpl"
install -D -m 755 contrib/omarchy/zapfast-theme "$root/usr/share/zapfast/omarchy/zapfast-theme"
cat > "$root/DEBIAN/control" <<CONTROL
Package: zapreallyfast
Version: $version
Architecture: amd64
Maintainer: Eduardo Henrique Teixeira <ehstbr@users.noreply.github.com>
Homepage: https://github.com/ehstbr/ZapReallyFast
Section: net
Priority: optional
Provides: fastsapp
Conflicts: zapfast, fastsapp
Replaces: zapfast, fastsapp
Depends: libc6 (>= 2.36), libgl1, libegl1, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libwayland-cursor0, libwayland-egl1, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrandr2, libasound2t64 | libasound2, libpipewire-0.3-0t64 | libpipewire-0.3-0, libgcc-s1, libstdc++6
Description: ZapReallyFast native WhatsApp client
 Desktop client for Debian with multiple accounts and an optional unified inbox.
CONTROL
dpkg-deb --root-owner-group --build "$root" "$output/zapreallyfast_${version}_amd64.deb"
