#!/bin/sh
# Передвигает закреплённое ядро на другой выпуск или коммит ratatosk-core:
# переписывает строку ratatosk-ffi в Cargo.toml и дописывает Cargo.lock.
#
#   tools/pin-core.sh v0.5.0     # на тег выпуска
#   tools/pin-core.sh <коммит>   # на коммит
#
# Тег и коммит должны быть на GitHub. Короткое имя коммита раскрывается
# по соседнему клону ../ratatosk-core, если он есть.
set -eu

here=$(cd "$(dirname "$0")/.." && pwd)
repo=https://github.com/sharap/ratatosk-core
want=${1:?"Укажите тег или коммит ratatosk-core"}

if git ls-remote --exit-code --tags "$repo" "refs/tags/$want" >/dev/null 2>&1; then
    pin="tag = \"$want\""
else
    case "$want" in
        *[!0-9a-f]*) full= ;;
        *) [ ${#want} -eq 40 ] && full=$want || full= ;;
    esac
    if [ -z "$full" ]; then
        full=$(git -C "$here/../ratatosk-core" rev-parse --verify "$want^{commit}" 2>/dev/null) || {
            echo "Не раскрыть «$want»: это не тег на GitHub, дайте полный хеш коммита (40 знаков)." >&2
            exit 1
        }
    fi
    pin="rev = \"$full\""
fi

line="ratatosk-ffi = { git = \"$repo\", $pin }"
sed -i "s|^ratatosk-ffi = { git = .*|$line|" "$here/Cargo.toml"
grep -qxF "$line" "$here/Cargo.toml" || { echo "Строка ratatosk-ffi в Cargo.toml не найдена." >&2; exit 1; }
(cd "$here" && cargo fetch -q)
echo "Ядро: $pin"
