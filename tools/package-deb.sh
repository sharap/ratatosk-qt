#!/bin/sh
# Собирает deb для системы, на которой запущен (Debian, Ubuntu).
#
#   tools/package-deb.sh            — собрать приложение и пакет
#   tools/package-deb.sh --no-build — упаковать уже собранное
#
# Пакет привязан к Qt этой системы: зависимости от библиотек выписывает
# dpkg-shlibdeps, и среди них точная версия закрытого ABI Qt. Собранное
# на Debian 12 ставится на Debian 12 и Ubuntu 24.04 (в обеих Qt 6.4.2).
# Не на Debian — tools/package-deb-chroot.sh.
#
# Нужны: Rust, g++, pkg-config, dpkg-dev, qt6-base-dev, qt6-base-private-dev,
# qt6-declarative-dev, qt6-declarative-private-dev, libdbus-1-dev, liblzma-dev.
set -eu

here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"
target=${CARGO_TARGET_DIR:-target}

if [ "${1:-}" != --no-build ]; then
    QMAKE=${QMAKE:-$(command -v qmake6)} cargo build --release
fi

version=$(sh packaging/version.sh)
arch=$(dpkg --print-architecture)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
pkg=$work/pkg

sh packaging/stage.sh "$target/release/ratatosk-qt" "$pkg" firewalld
# В Debian лицензия лежит рядом с документацией.
mkdir -p "$pkg/usr/share/doc/ratatosk-qt"
mv "$pkg/usr/share/licenses/ratatosk-qt/LICENSE" "$pkg/usr/share/doc/ratatosk-qt/copyright"
rm -r "$pkg/usr/share/licenses"

# Библиотеки — по бинарнику. dpkg-shlibdeps ждёт рядом debian/control.
mkdir -p "$work/debian"
printf 'Source: ratatosk-qt\n\nPackage: ratatosk-qt\nArchitecture: any\n' > "$work/debian/control"
libs=$(cd "$work" && dpkg-shlibdeps -O "$pkg/usr/bin/ratatosk-qt" 2>/dev/null | sed -n 's/^shlibs:Depends=//p')
# Переход на 64-битный time_t переименовал библиотеки (`libqt6core6` →
# `libqt6core6t64`): имени даётся пара, существует из неё одно.
libs=$(printf '%s\n' "$libs" | sed 's/, /\n/g' | awk '
    /^lib[^ ]*t64( |$)/ { name = $1; rest = substr($0, length(name) + 1); bare = name; sub(/t64$/, "", bare); print name rest " | " bare rest; next }
    /^lib/              { name = $1; rest = substr($0, length(name) + 1); print name rest " | " name "t64" rest; next }
                        { print }' | paste -sd, | sed 's/,/, /g')

# Модули QML грузятся по имени при запуске — их называем сами.
# Плагины GStreamer — тоже: Qt 6.4 играет записи через него и без них падает.
qml="qml6-module-qtquick, qml6-module-qtquick-controls, qml6-module-qtquick-dialogs, qml6-module-qtquick-layouts, qml6-module-qtquick-templates, qml6-module-qtquick-window, qml6-module-qtqml, qml6-module-qtqml-models, qml6-module-qtqml-workerscript, qml6-module-qtcore, qml6-module-qt-labs-platform, qml6-module-qt-labs-folderlistmodel, qml6-module-qt-labs-settings, qml6-module-qtmultimedia"
media="gstreamer1.0-plugins-base, gstreamer1.0-plugins-good"

mkdir -p "$pkg/DEBIAN"
cat > "$pkg/DEBIAN/control" <<CONTROL
Package: ratatosk-qt
Version: $version
Architecture: $arch
Maintainer: Ratatosk <noreply@ratatosk.invalid>
Section: net
Priority: optional
Installed-Size: $(du -sk "$pkg/usr" | cut -f1)
Depends: $libs, qt6-qpa-plugins, $qml, $media
Recommends: ffmpeg, gstreamer1.0-libav, libsecret-tools, pulseaudio-utils, libglib2.0-bin, qt6-wayland, qt6-image-formats-plugins
Suggests: firewalld, yggdrasil
Description: Ratatosk — private messaging without servers
 Messages travel over the local network, Tor, e-mail (chatmail), Nostr,
 the Yggdrasil mesh and Bluetooth; there is no central server.
 The window is Qt Quick, everything else is Rust.
CONTROL

mkdir -p dist
out=dist/ratatosk-qt_${version}_${arch}.deb
dpkg-deb --root-owner-group --build "$pkg" "$out" >/dev/null
echo "Готово: $out"
