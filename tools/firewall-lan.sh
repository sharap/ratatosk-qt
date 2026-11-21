#!/bin/sh
# Открывает локальную сеть Ratatosk в фаерволе этого компьютера.
#
#   tools/firewall-lan.sh            — в зоне нынешнего подключения
#   tools/firewall-lan.sh home       — в названной зоне firewalld
#   tools/firewall-lan.sh --remove   — убрать (зона — вторым доводом)
#
# Правило привязано к ЗОНЕ, а не к компьютеру целиком: в firewalld зона
# назначается каждому подключению отдельно. Домашней сети можно дать зону
# home и открыть Ratatosk только в ней — тогда в чужой сети (кафе, вокзал)
# входящие остаются закрытыми. Назначить зону подключению:
#
#   nmcli connection modify "<имя сети>" connection.zone home
#
# Нужны права администратора: скрипт зовёт sudo сам.
set -eu

here=$(cd "$(dirname "$0")/.." && pwd)
remove=no
if [ "${1:-}" = "--remove" ]; then
    remove=yes
    shift
fi

# --- postmarketOS и прочие системы с nftables без firewalld ---------------
if ! command -v firewall-cmd >/dev/null 2>&1; then
    if [ -d /etc/nftables.d ]; then
        if [ "$remove" = yes ]; then
            sudo rm -f /etc/nftables.d/50_ratatosk.nft
        else
            sudo install -m 0644 "$here/packaging/nftables/50_ratatosk.nft" /etc/nftables.d/50_ratatosk.nft
        fi
        if command -v rc-service >/dev/null 2>&1; then
            sudo rc-service nftables reload
        else
            sudo systemctl reload nftables
        fi
        echo "Готово: правила nftables обновлены."
        exit 0
    fi
    echo "Не нашёл ни firewalld, ни /etc/nftables.d — настройте фаервол вручную:" >&2
    echo "входящий UDP 5353 (mDNS) и входящий TCP 32768-60999." >&2
    exit 1
fi

# --- firewalld (Fedora и родня) -------------------------------------------
if [ "$(sudo firewall-cmd --state 2>/dev/null)" != running ]; then
    echo "firewalld не запущен — открывать нечего." >&2
    exit 1
fi

zone=${1:-}
if [ -z "$zone" ]; then
    # Зона подключения, через которое идёт маршрут по умолчанию.
    iface=$(ip route show default 2>/dev/null | awk '/default/ { for (i = 1; i < NF; i++) if ($i == "dev") { print $(i + 1); exit } }')
    if [ -n "$iface" ]; then
        zone=$(sudo firewall-cmd --get-zone-of-interface="$iface" 2>/dev/null || true)
    fi
    [ -n "$zone" ] || zone=$(sudo firewall-cmd --get-default-zone)
fi

if [ "$remove" = yes ]; then
    sudo firewall-cmd --permanent --zone="$zone" --remove-service=ratatosk || true
    sudo firewall-cmd --reload
    echo "Готово: Ratatosk убран из зоны «$zone»."
    exit 0
fi

sudo install -D -m 0644 "$here/packaging/firewalld/ratatosk.xml" /etc/firewalld/services/ratatosk.xml
# Новое описание службы firewalld видит только после перечитывания.
sudo firewall-cmd --reload
sudo firewall-cmd --permanent --zone="$zone" --add-service=ratatosk
sudo firewall-cmd --reload

echo "Готово: Ratatosk открыт в зоне «$zone»."
echo "Что теперь разрешено в этой зоне:"
sudo firewall-cmd --zone="$zone" --list-services
if [ "$zone" = public ]; then
    echo
    echo "Внимание: «public» — зона по умолчанию для любых сетей, в том числе чужих."
    echo "Чтобы открыть Ratatosk только дома, дайте домашней сети зону home:"
    echo "  nmcli connection modify \"<имя сети>\" connection.zone home"
    echo "  $0 home"
    echo "  $0 --remove public"
fi
