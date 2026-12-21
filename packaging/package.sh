#!/usr/bin/env bash
# Pack a built binary with its installer, as attached to each release.
#
# Usage, from anywhere: packaging/package.sh <binary> <package name>
# The package is left in dist/<package name>.tar.gz.
set -euo pipefail

binary="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
name="$2"
cd "$(dirname "$0")/.."

# A binary that does not start is worse than none.
"$binary" --version

package="dist/$name"
rm -rf "$package"
mkdir -p "$package/packaging/linux"
install -m755 "$binary" "$package/kalk"
install -m755 install.sh "$package/install.sh"
install -m644 LICENSE "$package/LICENSE"
install -m644 packaging/linux/kalk.desktop packaging/linux/kalk.svg \
    packaging/linux/kalk_48.png packaging/linux/kalk_256.png \
    "$package/packaging/linux/"

tar -C dist -czf "$package.tar.gz" "$name"
rm -rf "$package"
echo "$package.tar.gz"
