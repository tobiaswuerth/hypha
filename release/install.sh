#!/bin/sh
# Installs Hypha for the current user: it downloads the build for this system from Hypha's releases, checks it against
# the SHA256SUMS of that release, and puts the one binary into ~/.local/bin. Run it again to update.
#
#   HYPHA_VERSION   the version to install, such as 0.1.0, in place of the latest
#   HYPHA_INSTALL   the folder that gets the binary, in place of ~/.local/bin
#   HYPHA_RELEASES  where the releases are, in place of Hypha's on GitHub
#
# Everything runs from the last line, so that a download cut short runs nothing.
set -eu

fail() {
    echo "install.sh: $1" >&2
    exit 1
}

fetch() {
    case "$1" in
        https://*) protocols='=https' ;;
        *) protocols='=http,https' ;;
    esac
    curl --proto "$protocols" --tlsv1.2 --fail --silent --show-error --location --retry 3 --connect-timeout 30 \
        --max-time 600 --output "$2" "$1" ||
        fail "could not download $1: check the network, and the version if you named one, then run this again"
}

summed() {
    if command -v sha256sum > /dev/null 2>&1; then
        sha256sum -c "$1"
    else
        shasum -a 256 -c "$1"
    fi
}

main() {
    command -v curl > /dev/null 2>&1 || fail "needs curl to download: install it, then run this again"
    command -v sha256sum > /dev/null 2>&1 || command -v shasum > /dev/null 2>&1 ||
        fail "needs sha256sum or shasum to check the download: install one of them, then run this again"
    releases="${HYPHA_RELEASES:-https://github.com/tobiaswuerth/hypha/releases}"
    folder="${HYPHA_INSTALL:-$HOME/.local/bin}"
    system="$(uname -s) $(uname -m)"
    case "$system" in
        'Linux x86_64') target=x86_64-unknown-linux-musl ;;
        'Linux aarch64' | 'Linux arm64') target=aarch64-unknown-linux-musl ;;
        'Darwin arm64') target=aarch64-apple-darwin ;;
        'Darwin x86_64') target=x86_64-apple-darwin ;;
        MINGW* | MSYS* | CYGWIN*) fail "this script is for Linux and macOS: on Windows, run install.ps1 in PowerShell" ;;
        *) fail "there is no build for $system: build Hypha from its source, as its README.md says" ;;
    esac
    if test -n "${HYPHA_VERSION:-}"; then
        from="$releases/download/v$HYPHA_VERSION"
    else
        from="$releases/latest/download"
    fi
    archive="hypha-$target.tar.gz"
    work="$(mktemp -d)"
    trap 'rm -rf "$work"' EXIT
    fetch "$from/$archive" "$work/$archive"
    fetch "$from/SHA256SUMS" "$work/SHA256SUMS"
    grep "  $archive\$" "$work/SHA256SUMS" > "$work/expected" ||
        fail "the SHA256SUMS of the release do not name $archive, so the download cannot be checked: run this again"
    (cd "$work" && summed expected > /dev/null) ||
        fail "$archive is not the file its release names in SHA256SUMS: run this again, and do not use it if it stays"
    tar -xzf "$work/$archive" -C "$work"
    mkdir -p "$folder"
    cp "$work/hypha-$target/hypha" "$folder/hypha.new"
    mv -f "$folder/hypha.new" "$folder/hypha"
    echo "installed $("$folder/hypha" --version) as $folder/hypha"
    case ":$PATH:" in
        *":$folder:"*) ;;
        *) echo "$folder is not on your PATH: add the line  export PATH=\"$folder:\$PATH\"  to your shell's profile" ;;
    esac
}

main
