#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
dest="$PWD/packaging/vendor.tar.gz"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/.cargo"
cp Cargo.toml Cargo.lock build.rs "$work/"
cp -r src "$work/"
cd "$work"
cargo vendor --locked --versioned-dirs vendor > .cargo/config.toml
tar czf vendor.tar.gz vendor .cargo/config.toml
mv vendor.tar.gz "$dest"
cp "$(dirname "$dest")/Cargo.fedora44.lock" Cargo.lock
cargo vendor --locked --versioned-dirs vendor44 > /dev/null
mkdir -p extra/vendor
cp Cargo.lock extra/
for dir in vendor44/*; do
    name=${dir##*/}
    if [[ ! -f "vendor/$name/.cargo-checksum.json" ]] || ! cmp -s "$dir/.cargo-checksum.json" "vendor/$name/.cargo-checksum.json"; then
        mv "$dir" "extra/vendor/compat-$name"
    fi
done
tar -C extra -czf "$(dirname "$dest")/wineverk-rust194.tar.gz" Cargo.lock vendor
