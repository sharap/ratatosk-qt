#!/bin/sh
# Передвигает закреплённое ядро на другой коммит ratatosk-core:
# переписывает `rev` в Cargo.toml и дописывает Cargo.lock.
#
#   tools/pin-core.sh <коммит>
#
# Коммит должен быть отправлен на GitHub. Короткое имя раскрывается
# по соседнему клону ../ratatosk-core, если он есть.
set -eu

here=$(cd "$(dirname "$0")/.." && pwd)
commit=${1:?"Укажите коммит ratatosk-core"}

case "$commit" in
    *[!0-9a-f]*) full= ;;
    *) [ ${#commit} -eq 40 ] && full=$commit || full= ;;
esac
if [ -z "$full" ]; then
    full=$(git -C "$here/../ratatosk-core" rev-parse --verify "$commit^{commit}" 2>/dev/null) || {
        echo "Не раскрыть «$commit»: дайте полный хеш коммита (40 знаков)." >&2
        exit 1
    }
fi

sed -i "s|^\(ratatosk-ffi = { git = \"[^\"]*\", rev = \"\)[0-9a-f]*\"|\1$full\"|" "$here/Cargo.toml"
grep -q "rev = \"$full\"" "$here/Cargo.toml" || { echo "Строка ratatosk-ffi в Cargo.toml не найдена." >&2; exit 1; }
(cd "$here" && cargo fetch -q)
echo "Ядро: $full"
