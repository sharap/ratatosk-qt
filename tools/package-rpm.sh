#!/bin/sh
# Собирает rpm для системы, на которой запущен (Fedora и родня).
#
#   tools/package-rpm.sh            — собрать приложение и пакет
#   tools/package-rpm.sh --no-build — упаковать уже собранное
#
# Пакет привязан к Qt этой системы: собранное на Fedora 44 на более старой
# не запустится. Нужны rpm-build, Rust, компилятор C++, заголовки Qt 6
# (qt6-qtbase-devel, qt6-qtdeclarative-devel), dbus-devel и xz-devel.
# Если `qmake` лежит не в PATH, путь к нему задаёт переменная QMAKE.
set -eu

here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"

if [ "${1:-}" != --no-build ]; then
    cargo build --release
fi

version=$(sh packaging/version.sh)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

sh packaging/stage.sh target/release/ratatosk-qt "$work/stage" firewalld

rpmbuild -bb packaging/rpm/ratatosk-qt.spec \
    --define "_topdir $work/rpm" \
    --define "app_version $version" \
    --define "stage_dir $work/stage" >"$work/log" 2>&1 || { cat "$work/log" >&2; exit 1; }

mkdir -p dist
find "$work/rpm/RPMS" -name '*.rpm' -exec cp {} dist/ \;
echo "Готово:"
ls -1 dist/ratatosk-qt-"$version"-*.rpm
