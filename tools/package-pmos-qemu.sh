#!/bin/sh
# Собирает apk для PinePhone (aarch64, postmarketOS v25.12 = Alpine 3.23)
# не на телефоне, а здесь: в корне Alpine под qemu. Прав root не нужно —
# корень живёт в пространстве имён пользователя, как у package-deb-chroot.sh.
#
#   tools/package-pmos-qemu.sh
#
# Первая сборка идёт около полутора часов (16 ядер), пересборка короче:
# каталог target между запусками сохраняется. Корень — около 2,5 ГБ
# в ~/.cache/ratatosk-qt-pmos.
#
# Нужны: unshare (util-linux), запись о себе в /etc/subuid, qemu-user
# с binfmt для aarch64 (флаг F, как у qemu-user-static), apk.static
# и ключи Alpine. Их берёт из pmbootstrap; другие пути — APK_STATIC
# и ALPINE_KEYS (каталог с *.rsa.pub для aarch64).
#
# Пакет подписан ключом, который заводится в корне при первом запуске;
# на телефоне его нет, ставить с `--allow-untrusted`.
set -eu

here=$(cd "$(dirname "$0")/.." && pwd)
pmb=$HOME/.local/var/pmbootstrap
apk=${APK_STATIC:-$pmb/apk.static}
keys=${ALPINE_KEYS:-$pmb/chroot_rootfs_pine64-pinephone/usr/share/apk/keys/aarch64}
mirror=https://dl-cdn.alpinelinux.org/alpine/v3.23
root=${XDG_CACHE_HOME:-$HOME/.cache}/ratatosk-qt-pmos/v3.23-aarch64
cargo=${CARGO_HOME:-$HOME/.cargo}

[ -x "$apk" ] || { echo "Нет apk.static: укажите путь в APK_STATIC." >&2; exit 1; }
[ -e /proc/sys/fs/binfmt_misc/qemu-aarch64 ] || { echo "Нет binfmt для aarch64: поставьте qemu-user-static." >&2; exit 1; }

as_root() { unshare --map-auto --map-root-user --mount --pid --fork "$@"; }

if [ ! -e "$root/etc/alpine-release" ]; then
    ls "$keys"/*.pub >/dev/null 2>&1 || { echo "Нет ключей Alpine: укажите каталог в ALPINE_KEYS." >&2; exit 1; }
    mkdir -p "$root/etc/apk/keys"
    cp "$keys"/*.pub "$root/etc/apk/keys/"
    printf '%s\n' "$mirror/main" "$mirror/community" > "$root/etc/apk/repositories"
    as_root "$apk" --arch aarch64 --root "$root" --initdb -U add alpine-base
fi
cp /etc/resolv.conf "$root/etc/resolv.conf"

# Пакеты ставит apk хозяина: он быстрее, чем под qemu, и не теряет
# соединение. Зеркало иногда обрывает — отсюда повторы.
for try in 1 2 3; do
    as_root "$apk" --arch aarch64 --root "$root" add \
        alpine-sdk pkgconf rust cargo qt6-qtbase-dev qt6-qtdeclarative-dev \
        dbus-dev xz-dev linux-headers && break
    [ $try = 3 ] && exit 1
    sleep 5
done

# Крейты скачиваются здесь, в свой ~/.cargo: внутри корня сборка без сети.
(cd "$here" && cargo fetch -q)

# Исходники — копией: сборка не должна трогать target/ этой системы.
# Свой target у корня живёт рядом и переживает запуски.
# Удаляет из пространства имён: часть файлов принадлежит builder.
as_root rm -rf "$root/build/src" "$root/build/out"
mkdir -p "$root/build/src" "$root/build/out" "$root/build/target"
(cd "$here" && git ls-files -z | xargs -0 cp --parents -t "$root/build/src")
ln -s ../target "$root/build/src/target"

as_root sh -eu -c '
root=$1; cargo=$2
mkdir -p "$root/root/.cargo/registry" "$root/root/.cargo/git"
mount --rbind /dev "$root/dev"
mount -t proc proc "$root/proc"
mount --bind "$cargo/registry" "$root/root/.cargo/registry"
mount --bind "$cargo/git" "$root/root/.cargo/git"
# abuild от root не работает: упаковывает отдельный пользователь.
# opt-level 2 — обход падения rustc из Alpine 3.23 (см. README).
exec chroot "$root" /usr/bin/env -i HOME=/root PATH=/usr/sbin:/usr/bin:/sbin:/bin LANG=C.UTF-8 sh -eu -c "
    id builder >/dev/null 2>&1 || { adduser -D builder; addgroup builder abuild; }
    [ -e /home/builder/.abuild/abuild.conf ] || su builder -c \"abuild-keygen -a -n\" >/dev/null 2>&1
    cp /home/builder/.abuild/*.rsa.pub /etc/apk/keys/
    cd /build/src
    CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_OPT_LEVEL=2 QMAKE=/usr/lib/qt6/bin/qmake \
        cargo build --release --locked
    mkdir -p dist && chown -R builder dist /build/out
    su builder -c \"cd /build/src && QMAKE=/usr/lib/qt6/bin/qmake tools/package-pmos.sh --no-build\"
    cp dist/*.apk /build/out/
"
' sh "$root" "$cargo"

mkdir -p "$here/dist"
cp "$root"/build/out/*.apk "$here/dist/"
echo "Готово:"
ls -1 "$root"/build/out/ | sed 's|^|dist/|'
