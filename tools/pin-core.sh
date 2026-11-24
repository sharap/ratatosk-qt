#!/bin/sh
# Ядро для сборки: копия ratatosk-core, закреплённая на проверенном коммите.
# Рабочий каталог ядра переписывается и может не собираться — приложение
# собирается с этой копией. Сам ratatosk-core скрипт только читает.
#
#   tools/pin-core.sh            # на коммит, записанный ниже
#   tools/pin-core.sh <коммит>   # на другой
set -eu

pinned=81e8d50

here=$(cd "$(dirname "$0")/.." && pwd)
source=$here/../ratatosk-core
copy=$here/../ratatosk-core-stable
commit=${1:-$pinned}

if [ ! -d "$copy/.git" ]; then
    git clone -q --no-hardlinks "$source" "$copy"
else
    git -C "$copy" fetch -q origin
fi
git -C "$copy" checkout -q --detach "$commit"
echo "Ядро: $(git -C "$copy" log --oneline -1)"
