# Пакет из уже собранного приложения: сборку ведёт tools/package-rpm.sh,
# сюда приходит разложенное по каталогам (packaging/stage.sh).
%global debug_package %{nil}
# Бинарник уже без отладочных сведений; повторная обработка не нужна.
%global __os_install_post %{nil}

Name:           ratatosk-qt
Version:        %{app_version}
Release:        1%{?dist}
Summary:        Ratatosk — private messaging without servers
Summary(ru):    Ratatosk — переписка без серверов
License:        GPL-3.0-only

# Библиотеки Qt rpm находит сам по бинарнику. Модули QML он не видит —
# они грузятся по имени при запуске, — поэтому пакеты с ними названы явно:
# QtQuick, Controls, Dialogs, Effects, Layouts, labs.platform лежат
# в qtdeclarative, проигрывание и камера — в qtmultimedia.
Requires:       qt6-qtdeclarative%{?_isa}
Requires:       qt6-qtmultimedia%{?_isa}
# Без этого приложение работает, но чего-то в нём не будет:
# ffmpeg — запись голосовых и видеосообщений, превью видео;
# libsecret (secret-tool) — привязка аккаунта к устройству и второй экран;
# pulseaudio-utils (pactl) — выбор микрофона;
# qtimageformats — картинки WebP; qtwayland — окно на Wayland.
Recommends:     /usr/bin/ffmpeg
Recommends:     libsecret
Recommends:     pulseaudio-utils
Recommends:     qt6-qtimageformats%{?_isa}
Recommends:     qt6-qtwayland%{?_isa}

%description
Private messenger without central servers: local network, Tor, e-mail
(chatmail), Nostr, Yggdrasil mesh and Bluetooth carry the messages.
The window is Qt Quick, everything else is Rust.

%description -l ru
Переписка без центральных серверов: сообщения идут по локальной сети,
через Tor, почту (chatmail), Nostr, меш Yggdrasil и Bluetooth.
Окно — Qt Quick, всё остальное — Rust.

%install
cp -a %{stage_dir}/. %{buildroot}/

%files
%license /usr/share/licenses/ratatosk-qt/LICENSE
/usr/bin/ratatosk-qt
/usr/share/applications/ratatosk-qt.desktop
/usr/share/icons/hicolor/512x512/apps/ratatosk-qt.png
/usr/lib/firewalld/services/ratatosk.xml
