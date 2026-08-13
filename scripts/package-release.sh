#!/usr/bin/env bash
set -Eeuo pipefail

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$repo_root"

binary=${1:-target/release/whale}
target=${2:-$(rustc -vV | sed -n 's/^host: //p')}
output_dir=${3:-dist}
version=${WHALE_VERSION:-$(sed -n 's/^version = "\([^"]*\)"/\1/p' crates/codegen/xai-grok-pager-bin/Cargo.toml | head -1)}

[[ -n "$version" ]] || { echo "could not resolve Whale version" >&2; exit 1; }
[[ -x "$binary" ]] || { echo "release binary is missing or not executable: $binary" >&2; exit 1; }

package="whale-${version}-${target}"
staging=$(mktemp -d "${TMPDIR:-/tmp}/whale-package.XXXXXX")
trap 'rm -rf "$staging"' EXIT
root="$staging/package/$package"
verify_root="$staging/verify"

mkdir -p "$root/bin" "$root/completions" "$root/docs" "$verify_root" "$output_dir"
install -m 0755 "$binary" "$root/bin/whale"
install -m 0644 README.md LICENSE THIRD-PARTY-NOTICES CHANGELOG.md SECURITY.md "$root/"
install -m 0644 docs/INSTALL.md docs/SECURITY-MODEL.md docs/ARCHITECTURE.md "$root/docs/"

for shell in bash zsh fish powershell elvish; do
  "$binary" completions "$shell" >"$root/completions/whale.$shell"
done

"$root/bin/whale" --help >/dev/null
"$root/bin/whale" version --json >/dev/null
WHALE_HOME="$staging/home" "$root/bin/whale" models >/dev/null
WHALE_BINARY="$root/bin/whale" scripts/check-product-boundary.sh

archive="$output_dir/$package.tar.gz"
tar -C "$staging/package" -czf "$archive" "$package"

if tar -tzf "$archive" | grep -Eq '(^/|(^|/)\.\.(/|$))'; then
  echo "archive contains an unsafe path" >&2
  exit 1
fi
tar -xzf "$archive" -C "$verify_root"
extracted_binary="$verify_root/$package/bin/whale"
[[ -x "$extracted_binary" ]] || { echo "archive lost executable permissions" >&2; exit 1; }
"$extracted_binary" --help >/dev/null
"$extracted_binary" version --json >/dev/null

if command -v shasum >/dev/null 2>&1; then
  (cd "$output_dir" && shasum -a 256 "$(basename "$archive")") >"$archive.sha256"
else
  (cd "$output_dir" && sha256sum "$(basename "$archive")") >"$archive.sha256"
fi

echo "$archive"
