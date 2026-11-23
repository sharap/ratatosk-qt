#!/bin/sh
# Собирает apk для postmarketOS (и Alpine) — на самом устройстве.
#
#   tools/package-pmos.sh            — собрать приложение и пакет
#   tools/package-pmos.sh --no-build — упаковать уже собранное
#
# Нужны: alpine-sdk (abuild), ключ подписи (`abuild-keygen -a`), членство
# в группе abuild, Rust, g++ и заголовки Qt 6 (qt6-qtbase-dev,
# qt6-qtdeclarative-dev). Если `qmake` лежит не в PATH, путь к нему задаёт
# QMAKE; доводы для cargo (например `--offline`) — CARGO_FLAGS.
#
# Пакет подписан ключом этого устройства. Чтобы apk ему верил, открытая
# половина ключа должна лежать в /etc/apk/keys; иначе при установке
# нужен `--allow-untrusted`.
set -eu

here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"

if [ "${1:-}" != --no-build ]; then
    # shellcheck disable=SC2086
    cargo build --release ${CARGO_FLAGS:-}
fi

version=$(sh packaging/version.sh)
arch=$(apk --print-arch)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

sh packaging/stage.sh target/release/ratatosk-qt "$work/stage" nftables
mkdir "$work/apk"
tar -C "$work" -cf "$work/apk/ratatosk-qt-stage.tar" stage
rm -rf "$work/stage"
sed -e "s/@VERSION@/$version/" -e "s/@ARCH@/$arch/" packaging/pmos/APKBUILD.in > "$work/apk/APKBUILD"

mkdir -p dist
(
    cd "$work/apk"
    abuild checksum >/dev/null
    # -d: зависимостей для сборки нет, ставить нечего — и права root
    # не понадобятся. -P: готовое кладётся сюда, а не в ~/packages.
    abuild -d -P "$work/out" >"$work/log" 2>&1 || { cat "$work/log" >&2; exit 1; }
)
find "$work/out" -name '*.apk' -exec cp {} dist/ \;
echo "Готово:"
ls -1 dist/ratatosk-qt-*"$version"-r*.apk
