#!/bin/sh
# Раскладывает собранное приложение по каталогам системы — одинаково для
# rpm, deb и apk. Сам ничего не собирает.
#
#   packaging/stage.sh <готовый бинарник> <корень пакета> [firewalld|nftables|none]
#
# Третий довод — какие правила фаервола положить рядом: описание службы
# firewalld (Fedora, Debian), правило nftables (postmarketOS) или ничего.
set -eu

bin=$1
root=$2
firewall=${3:-none}
here=$(cd "$(dirname "$0")/.." && pwd)

install -Dm755 "$bin" "$root/usr/bin/ratatosk-qt"
# Отладочные сведения занимают две трети файла, а человеку не нужны.
"${STRIP:-strip}" --strip-unneeded "$root/usr/bin/ratatosk-qt"

install -Dm644 "$here/packaging/ratatosk-qt.desktop" "$root/usr/share/applications/ratatosk-qt.desktop"
install -Dm644 "$here/assets/icon.png" "$root/usr/share/icons/hicolor/512x512/apps/ratatosk-qt.png"
install -Dm644 "$here/LICENSE" "$root/usr/share/licenses/ratatosk-qt/LICENSE"

case "$firewall" in
    firewalld)
        # Описание службы само ничего не открывает: в зону её добавляет
        # человек (см. README, «Фаервол и локальная сеть»).
        install -Dm644 "$here/packaging/firewalld/ratatosk.xml" "$root/usr/lib/firewalld/services/ratatosk.xml"
        ;;
    nftables)
        # Имя своё: у пакета приложения на Compose такой же файл.
        install -Dm644 "$here/packaging/nftables/50_ratatosk.nft" "$root/etc/nftables.d/50_ratatosk-qt.nft"
        ;;
    none) ;;
    *) echo "не знаю правил «$firewall»" >&2; exit 1 ;;
esac
