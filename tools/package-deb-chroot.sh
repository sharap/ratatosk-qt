#!/bin/sh
# Собирает deb не на Debian: в корне Debian, развёрнутом в домашнем каталоге.
# Прав root не нужно — корень живёт в пространстве имён пользователя.
#
#   tools/package-deb-chroot.sh                  — Debian 12 с deb.debian.org
#   DEBIAN_MIRROR=file:///путь/к/зеркалу tools/package-deb-chroot.sh
#   DEBIAN_SUITE=trixie tools/package-deb-chroot.sh
#
# Первый запуск разворачивает корень и ставит в него сборочные пакеты
# (около 1,5 ГБ в ~/.cache/ratatosk-qt-deb), следующие берут готовый.
# Rust в корень не ставится: берётся свой, из ~/.cargo и ~/.rustup.
#
# Нужны: unshare и newuidmap (util-linux, shadow-utils), запись о себе
# в /etc/subuid и debootstrap. Без debootstrap в системе он берётся из
# самого зеркала, если оно лежит на диске.
set -eu

here=$(cd "$(dirname "$0")/.." && pwd)
core=$(cd "$here/../ratatosk-core-stable" && pwd)
suite=${DEBIAN_SUITE:-bookworm}
mirror=${DEBIAN_MIRROR:-http://deb.debian.org/debian}
cache=${XDG_CACHE_HOME:-$HOME/.cache}/ratatosk-qt-deb
root=$cache/$suite
mkdir -p "$cache"

# Команда от «root» пространства имён, со всеми uid из /etc/subuid:
# dpkg раздаёт файлы разным владельцам, одного uid ему мало.
as_root() { unshare --map-auto --map-root-user --mount --pid --fork "$@"; }

if [ ! -e "$root/etc/debian_version" ]; then
    if command -v debootstrap >/dev/null; then
        bootstrap=debootstrap
    else
        case "$mirror" in
            file://*) ;;
            *) echo "Нет debootstrap: поставьте его или укажите зеркало на диске (DEBIAN_MIRROR=file://…)." >&2; exit 1 ;;
        esac
        deb=$(ls "${mirror#file://}"/pool/main/d/debootstrap/debootstrap_*_all.deb | tail -1)
        rm -rf "$cache/debootstrap" && mkdir -p "$cache/debootstrap"
        member=$(ar t "$deb" | grep '^data\.tar')
        ar p "$deb" "$member" | tar -xa -C "$cache/debootstrap" -f - 2>/dev/null \
            || ar p "$deb" "$member" | tar -xz -C "$cache/debootstrap"
        export DEBOOTSTRAP_DIR=$cache/debootstrap/usr/share/debootstrap
        bootstrap=$cache/debootstrap/usr/sbin/debootstrap
    fi
    # `container=lxc`: debootstrap тогда не создаёт устройства через mknod
    # (в пространстве имён нельзя), а привязывает существующие.
    as_root env container=lxc PATH="/usr/sbin:/sbin:$PATH" \
        "$bootstrap" --variant=minbase --no-check-gpg "$suite" "$root" "$mirror"
fi

# Внутри корня: зеркало, исходники (приложение и ядро рядом, как снаружи)
# и свой Rust. Сборка идёт в отдельный каталог target, чтобы не мешать
# сборке под свою систему.
as_root sh -eu -c '
root=$1; mirror=$2; suite=$3; here=$4; core=$5
mkdir -p "$root/src/Ratatosk-qt" "$root/src/ratatosk-core-stable" "$root/cargo" "$root/rustup" "$root/mirror"
mount --rbind /dev "$root/dev"
mount -t proc proc "$root/proc"
mount --bind "$here" "$root/src/Ratatosk-qt"
mount --bind "$core" "$root/src/ratatosk-core-stable"
mount --bind "${CARGO_HOME:-$HOME/.cargo}" "$root/cargo"
mount --bind "${RUSTUP_HOME:-$HOME/.rustup}" "$root/rustup"
case "$mirror" in
    file://*) mount --bind "${mirror#file://}" "$root/mirror"; source="[trusted=yes] file:///mirror" ;;
    *) cp /etc/resolv.conf "$root/etc/resolv.conf"; source=$mirror ;;
esac
echo "deb $source $suite main" > "$root/etc/apt/sources.list"
# apt сбрасывает права до пользователя _apt, а в пространстве имён нельзя.
echo "APT::Sandbox::User \"root\";" > "$root/etc/apt/apt.conf.d/99sandbox"
exec env -i HOME=/root TERM=dumb LANG=C.UTF-8 DEBIAN_FRONTEND=noninteractive \
    PATH=/cargo/bin:/usr/sbin:/usr/bin:/sbin:/bin CARGO_HOME=/cargo RUSTUP_HOME=/rustup \
    http_proxy="${http_proxy:-}" https_proxy="${https_proxy:-}" \
    chroot "$root" sh -eu -c "
        apt-get update -q >/dev/null
        apt-get install -y -q --no-install-recommends g++ pkg-config dpkg-dev ca-certificates \
            qt6-base-dev qt6-base-private-dev qt6-declarative-dev qt6-declarative-private-dev \
            libdbus-1-dev liblzma-dev >/dev/null
        cd /src/Ratatosk-qt
        CARGO_TARGET_DIR=target/deb-$suite tools/package-deb.sh
    "
' sh "$root" "$mirror" "$suite" "$here" "$core"
