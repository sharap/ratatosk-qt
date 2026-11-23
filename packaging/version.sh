#!/bin/sh
# Версия приложения — та, что записана в Cargo.toml.
here=$(cd "$(dirname "$0")/.." && pwd)
sed -n 's/^version = "\(.*\)"$/\1/p' "$here/Cargo.toml" | head -1
