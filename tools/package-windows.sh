#!/bin/sh
# Собирает приложение под Windows на Linux (кросс-сборка MinGW) и кладёт
# в dist/ папку, которую можно запускать как есть.
#
#   tools/package-windows.sh            — собрать приложение и папку
#   tools/package-windows.sh --no-build — собрать папку из уже собранного
#
# Нужны (Fedora): mingw64-gcc-c++, mingw64-qt6-qtbase, -qtdeclarative,
# -qtmultimedia, -qtimageformats, -qtsvg и цель Rust:
#   rustup target add x86_64-pc-windows-gnu
#
# Собирается со всеми дорогами, кроме Bluetooth: его под Windows нет вовсе.
# Другой набор задаёт FEATURES; пустая строка — одна локальная сеть.
set -eu

here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
triple=x86_64-pc-windows-gnu
mingw=${MINGW_ROOT:-/usr/x86_64-w64-mingw32/sys-root/mingw}

features=${FEATURES-tor mail nostr ygg-node}

if [ "${1:-}" != --no-build ]; then
    # --no-zstd: Qt под MinGW собран без zstd и сжатые им ресурсы не прочтёт.
    CXX_QT_AUTORCC_OPTIONS=--no-zstd \
    QMAKE=${QMAKE:-$(command -v x86_64-w64-mingw32-qmake-qt6)} \
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
        cargo build --release --target $triple --no-default-features ${features:+--features "$features"}
fi

version=$(sh packaging/version.sh)
out=dist/ratatosk-qt-$version-windows-x64
rm -rf "$out" && mkdir -p "$out"
cp "target/$triple/release/ratatosk-qt.exe" "$out/"
x86_64-w64-mingw32-strip "$out/ratatosk-qt.exe"
cp LICENSE "$out/LICENSE.txt"
# Пометка «пробная сборка»: что работает, что нет. Концы строк — как
# у Windows и метка UTF-8 в начале: иначе старый Блокнот склеит строки
# и не узнает кириллицу.
{ printf '\357\273\277'; sed 's/$/\r/' packaging/windows/README.txt; } > "$out/README.txt"

# Плагины Qt: окно, картинки, значки, стиль, проигрывание.
for kind in platforms imageformats iconengines styles multimedia; do
    [ -d "$mingw/lib/qt6/plugins/$kind" ] || continue
    mkdir -p "$out/$kind"
    cp "$mingw/lib/qt6/plugins/$kind"/*.dll "$out/$kind/"
done
# Модули QML, которые окно зовёт по имени.
for module in QtQuick QtQml QtCore QtMultimedia Qt/labs/platform Qt/labs/folderlistmodel Qt/labs/settings; do
    [ -d "$mingw/lib/qt6/qml/$module" ] || { echo "нет модуля QML $module" >&2; exit 1; }
    mkdir -p "$out/qml/$module"
    cp -r "$mingw/lib/qt6/qml/$module/." "$out/qml/$module/"
done
# Лишнее в модулях: описания типов для редактора и отладочные символы.
find "$out/qml" \( -name '*.qmltypes' -o -name '*.debug' -o -name '*.prl' \) -delete

# Библиотеки: всё, что просят exe, плагины и модули, — по цепочке.
todo=$(find "$out" \( -name '*.exe' -o -name '*.dll' \))
while [ -n "$todo" ]; do
    next=
    for file in $todo; do
        for dll in $(x86_64-w64-mingw32-objdump -p "$file" | sed -n 's/^\s*DLL Name: //p'); do
            [ -e "$out/$dll" ] && continue
            # Чего нет в MinGW — библиотеки самой Windows.
            [ -e "$mingw/bin/$dll" ] || continue
            cp "$mingw/bin/$dll" "$out/"
            next="$next $out/$dll"
        done
    done
    todo=$next
done

# Библиотеки MinGW лежат с отладочными сведениями: без них папка вдвое легче.
find "$out" -name '*.dll' -exec x86_64-w64-mingw32-strip --strip-debug {} +

# Где искать плагины и модули: рядом с программой.
printf '[Paths]\nPlugins = .\nQmlImports = qml\n' > "$out/qt.conf"

# Та же папка одним файлом: распаковать и запустить ratatosk-qt.exe.
if command -v zip >/dev/null; then
    rm -f "$out.zip"
    (cd dist && zip -qr9 "$(basename "$out").zip" "$(basename "$out")")
    echo "Готово: $out.zip ($(du -sh "$out.zip" | cut -f1)), папка $(du -sh "$out" | cut -f1)"
else
    echo "Готово: $out ($(du -sh "$out" | cut -f1)); zip не найден, архив не собран"
fi
