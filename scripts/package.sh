#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
version=$(cargo pkgid -p onlycode)
version=${version##*[#@]}

if [[ ${GITHUB_REF_TYPE:-} == tag && $GITHUB_REF_NAME != "v$version" ]]; then
  echo "Tag $GITHUB_REF_NAME does not match version $version in Cargo.toml" >&2
  exit 1
fi

copy_licenses() {
  mkdir -p "$1"
  cp docs/LICENSE docs/NOTICE "$1/"
  tar -cf - assets/icons/interface/LICENSE assets/icons/files/*/LICENSE* | tar -xf - -C "$1"
}

package_macos() {
  local app=dist/OnlyCode.app
  mkdir -p "$app/Contents/MacOS"
  cp target/release/OnlyCode "$app/Contents/MacOS/"
  sed "s/VERSION/$version/" packaging/macos/Info.plist >"$app/Contents/Info.plist"
  copy_licenses "$app/Contents/Resources"
  codesign --force --sign - "$app"
  ditto -c -k --keepParent "$app" "dist/OnlyCode-$version-macos-$(uname -m).zip"
}

package_windows() {
  copy_licenses dist/OnlyCode
  cp target/release/OnlyCode.exe dist/OnlyCode/
  (cd dist && 7z a "OnlyCode-$version-windows-x86_64.zip" OnlyCode)
}

package_linux() {
  copy_licenses dist/OnlyCode
  cp target/release/OnlyCode dist/OnlyCode/
  tar -czf "dist/OnlyCode-$version-linux-$(uname -m).tar.gz" -C dist OnlyCode
}

rm -rf dist
case "$(uname -s)" in
  Darwin) platform=macos ;;
  Linux) platform=linux ;;
  *)
    platform=windows
    export RUSTFLAGS="-C target-feature=+crt-static"
    ;;
esac

cargo build --release --locked -p onlycode
"package_$platform"
