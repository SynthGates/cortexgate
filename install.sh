#!/bin/sh
# Bootstrap only the manager. It independently verifies the complete release.
# --enable-permit forwards owner-confirmed preflight to the signed manager.
set -eu
umask 077
caller_path=${PATH:-/usr/bin:/bin}
PATH=/usr/bin:/bin:/usr/sbin:/sbin
export PATH
base=${CORTEXGATE_RELEASE_URL:-https://github.com/SynthGates/CortexGate/releases/download}
tag=${CORTEXGATE_TAG:-v8.0.0}
case $(uname -s) in Darwin) os=macos;; Linux) os=linux;; *) echo 'Use install.ps1 on Windows' >&2; exit 1;; esac
case $(uname -m) in aarch64|arm64) arch=aarch64;; x86_64|amd64) arch=x86_64;; *) echo 'Unsupported CPU' >&2; exit 1;; esac
target="$os-$arch"
if [ "$target" = macos-aarch64 ]; then target=macos-arm64; fi
printf '%s\n' "$tag" | grep -Eq '^v[0-9A-Za-z.-]+$' || exit 1
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
trap 'exit 1' INT TERM HUP
get(){
 url="$base/$tag/$target-$1"
 case "$base" in
 https://*) curl -q -fsSL --proto '=https' --proto-redir '=https' --max-time 180 --max-filesize "$2" -o "$dir/$1" "$url";;
 http://127.0.0.1:*) printf '%s\n' "$base" | grep -Eq '^http://127\.0\.0\.1:[0-9]+(/[-A-Za-z0-9._/]*)?$' || exit 1
 curl -q -fsS --noproxy '*' --max-time 180 --max-filesize "$2" -o "$dir/$1" "$url";;
 *) echo 'Use HTTPS for releases' >&2; exit 1;;
 esac
}
get SHA256SUMS 65536
get SHA256SUMS.sig 65536
printf '%s\n' 'cortex-release ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIPCH4ql8KASgCBW7DgdWTZa072HuwD/gAcdFU//C4gba' >"$dir/signers"
ssh-keygen -Y verify -q -I cortex-release -f "$dir/signers" -n cortexgate-release-v1 -s "$dir/SHA256SUMS.sig" <"$dir/SHA256SUMS"
[ "$(head -1 "$dir/SHA256SUMS")" = "cortexgate-release-v1 $tag $target" ]
hash=$(awk '$2=="cortexgate"{n++;print $1} END{if(n!=1)exit 1}' "$dir/SHA256SUMS")
get cortexgate 134217728
if command -v sha256sum >/dev/null; then actual=$(sha256sum <"$dir/cortexgate");else actual=$(shasum -a 256 <"$dir/cortexgate");fi
[ "${actual%% *}" = "$hash" ] || { echo 'Invalid CortexGate checksum' >&2; exit 1; }
chmod 700 "$dir/cortexgate"
PATH="$caller_path" "$dir/cortexgate" setup --url "$base" --tag "$tag" "$@"
