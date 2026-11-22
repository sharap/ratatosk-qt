//! Подбор узлов меша и реле nostr «поближе» — как помощник в приложении
//! для Android.
//!
//! Узлов и реле в сборке нет и не будет: пир меша видит, от кого и кому
//! идут пакеты, реле — кто с кем переписывается, и выбирать их за человека
//! нельзя. Поэтому список **приносится** во время работы (это умеет ядро),
//! отсюда берётся предложение, а включает человек — увидев, что включает.
//!
//! Здесь только география: в каком каталоге чужого репозитория искать
//! страну. Адресов в этом файле нет.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        // Страна по настройкам системы (двухбуквенный код); пусто — не названа.
        #[qproperty(QString, home)]
        // Узлы меша: idle, looking, found, pick (страну выбирает человек),
        // refused.
        #[qproperty(QString, peers_state, cxx_name = "peersState")]
        #[qproperty(QString, peers_region, cxx_name = "peersRegion")]
        #[qproperty(QString, peers_country, cxx_name = "peersCountry")]
        // Всё принесённое, по одному на строку, в порядке источника.
        #[qproperty(QString, peers_found, cxx_name = "peersFound")]
        // Что предлагаем отметить: до трёх узлов разных владельцев.
        #[qproperty(QString, peers_picked, cxx_name = "peersPicked")]
        #[qproperty(QString, peers_refusal, cxx_name = "peersRefusal")]
        // Области источника и страны выбранной области — для выбора руками.
        #[qproperty(QString, regions)]
        #[qproperty(QString, countries)]
        // Что сказать над перечнем стран: перечень не приехал (тогда
        // в `countries` — страны области из нашей таблицы имён, догадкой)
        // или названной страны в списке нет. Пусто — сказать нечего.
        #[qproperty(QString, countries_note, cxx_name = "countriesNote")]
        // Реле: idle, looking, wider (в своих краях не нашлось — ищем где
        // угодно), found, refused.
        #[qproperty(QString, relays_state, cxx_name = "relaysState")]
        // «адрес, табуляция, ответ в мс (пусто — не мерили), табуляция,
        // страна», по одному на строку, ближние первыми.
        #[qproperty(QString, relays_found, cxx_name = "relaysFound")]
        #[qproperty(QString, relays_refusal, cxx_name = "relaysRefusal")]
        // Чем платят за поход за реле — слова ядра, показать до нажатия.
        #[qproperty(QString, relay_notice, cxx_name = "relayNotice")]
        // Серверы chatmail: idle, looking, found, refused.
        #[qproperty(QString, servers_state, cxx_name = "serversState")]
        // «имя, табуляция, ссылка для заведения ящика, табуляция, пояснение
        // составителей перечня (чужой текст)», по одному на строку,
        // в порядке источника.
        #[qproperty(QString, servers_found, cxx_name = "serversFound")]
        #[qproperty(QString, servers_refusal, cxx_name = "serversRefusal")]
        // Чем платят за поход за перечнем — слова ядра, показать до нажатия.
        #[qproperty(QString, server_notice, cxx_name = "serverNotice")]
        type Nearby = super::NearbyRust;

        /// Приносит публичный перечень chatmail-серверов.
        #[qinvokable]
        #[cxx_name = "lookServers"]
        fn look_servers(self: Pin<&mut Nearby>);

        /// Забыть принесённый перечень серверов.
        #[qinvokable]
        #[cxx_name = "forgetServers"]
        fn forget_servers(self: Pin<&mut Nearby>);

        /// Ищет узлы меша в стране из настроек системы.
        #[qinvokable]
        #[cxx_name = "lookPeers"]
        fn look_peers(self: Pin<&mut Nearby>);

        /// То же для области и страны, названных человеком.
        #[qinvokable]
        #[cxx_name = "lookIn"]
        fn look_in(self: Pin<&mut Nearby>, region: &QString, country: &QString);

        /// Приносит перечень стран области — для выбора руками.
        #[qinvokable]
        #[cxx_name = "listCountries"]
        fn list_countries(self: Pin<&mut Nearby>, region: &QString);

        /// Ищет реле: своя страна и соседи, а не нашлось — где угодно.
        #[qinvokable]
        #[cxx_name = "lookRelays"]
        fn look_relays(self: Pin<&mut Nearby>);

        /// Ищет реле в области, названной человеком; пустая — где угодно.
        #[qinvokable]
        #[cxx_name = "lookRelaysIn"]
        fn look_relays_in(self: Pin<&mut Nearby>, region: &QString);

        /// Забыть принесённое: настройкой оно не стало.
        #[qinvokable]
        fn forget(self: Pin<&mut Nearby>);
    }

    impl cxx_qt::Threading for Nearby {}
    impl cxx_qt::Initialize for Nearby {}
}

use std::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use ratatosk_ffi::{FfiPeerListRefusal, FfiRelayCandidate, FfiRelayListRefusal, RatatoskClient, RatatoskError};

use crate::account;

pub struct NearbyRust {
    home: QString,
    peers_state: QString,
    peers_region: QString,
    peers_country: QString,
    peers_found: QString,
    peers_picked: QString,
    peers_refusal: QString,
    regions: QString,
    countries: QString,
    countries_note: QString,
    relays_state: QString,
    relays_found: QString,
    relays_refusal: QString,
    relay_notice: QString,
    servers_state: QString,
    servers_found: QString,
    servers_refusal: QString,
    server_notice: QString,
    servers_ask: u32,
    /// Номер последней просьбы. Поход идёт до минуты, и человек успевает
    /// попросить другое: ответ на прежнюю просьбу не должен лечь поверх.
    peers_ask: u32,
    relays_ask: u32,
}

impl Default for NearbyRust {
    fn default() -> Self {
        Self {
            home: QString::default(),
            peers_state: QString::from("idle"),
            peers_region: QString::default(),
            peers_country: QString::default(),
            peers_found: QString::default(),
            peers_picked: QString::default(),
            peers_refusal: QString::default(),
            regions: QString::default(),
            countries: QString::default(),
            countries_note: QString::default(),
            relays_state: QString::from("idle"),
            relays_found: QString::default(),
            relays_refusal: QString::default(),
            relay_notice: QString::default(),
            servers_state: QString::from("idle"),
            servers_found: QString::default(),
            servers_refusal: QString::default(),
            server_notice: QString::default(),
            servers_ask: 0,
            peers_ask: 0,
            relays_ask: 0,
        }
    }
}

impl cxx_qt::Initialize for qobject::Nearby {
    fn initialize(mut self: Pin<&mut Self>) {
        self.as_mut().set_home(QString::from(&country_code().unwrap_or_default()));
        self.as_mut().set_relay_notice(QString::from(&ratatosk_ffi::relay_source_notice()));
        self.as_mut().set_server_notice(QString::from(&ratatosk_ffi::mail_server_source_notice()));
        // Области — из своей таблицы: она же ведёт от страны к области,
        // и нужна до всякого похода (и узлам, и реле).
        let regions: Vec<&str> = REGIONS.iter().map(|(region, _)| *region).collect();
        self.as_mut().set_regions(QString::from(&regions.join("\n")));
    }
}

/// Что принёс поход за узлами.
enum Peers {
    Found { region: String, country: String, all: Vec<String> },
    /// Страна не та или не названа: выбирать человеку. `note` — почему
    /// перечень не настоящий (слова ядра), пусто — настоящий.
    Pick { region: String, countries: Vec<String>, note: String },
    Refused(String),
}

const CLOSED: &str = "Аккаунт закрыт";

impl qobject::Nearby {
    pub fn look_peers(mut self: Pin<&mut Self>) {
        let code = country_code();
        self.as_mut().set_home(QString::from(&code.clone().unwrap_or_default()));
        if account::core().is_none() {
            return self.show_peers(Peers::Refused(CLOSED.to_owned()));
        }
        let Some((code, region)) = code.and_then(|code| region_of(&code).map(|region| (code, region.to_owned())))
        else {
            // Страну система не называет: область и страну выберет человек.
            return self.show_peers(Peers::Pick { region: String::new(), countries: Vec::new(), note: String::new() });
        };
        let guess = country_file(&code);
        self.ask_peers(move |client| look(client, &region, guess.as_deref()));
    }

    pub fn look_in(self: Pin<&mut Self>, region: &QString, country: &QString) {
        let (region, country) = (region.to_string(), country.to_string().trim().to_lowercase());
        self.ask_peers(move |client| {
            peers_of(client, &region, &country).unwrap_or_else(|| {
                // Промах по имени не должен выглядеть тишиной.
                let mut offer = pick(client, &region);
                if let Peers::Pick { note, .. } = &mut offer {
                    let missing = format!("Узлов для «{country}» в списке нет — выберите другую страну.");
                    *note = if note.is_empty() { missing } else { format!("{missing} {note}") };
                }
                offer
            })
        });
    }

    pub fn list_countries(self: Pin<&mut Self>, region: &QString) {
        let region = region.to_string();
        self.ask_peers(move |client| pick(client, &region));
    }

    /// Поход на своём потоке: вызов ядра блокирующий, до десятков секунд.
    fn ask_peers(mut self: Pin<&mut Self>, work: impl FnOnce(&RatatoskClient) -> Peers + Send + 'static) {
        let Some(core) = account::core() else {
            return self.show_peers(Peers::Refused(CLOSED.to_owned()));
        };
        let ask = self.peers_ask.wrapping_add(1);
        self.as_mut().rust_mut().peers_ask = ask;
        self.as_mut().set_peers_state(QString::from("looking"));
        let qt_thread = self.qt_thread();
        let client = core.client.clone();
        std::thread::spawn(move || {
            let brought = work(&client);
            let _ = qt_thread.queue(move |nearby| {
                if nearby.peers_ask == ask {
                    nearby.show_peers(brought);
                }
            });
        });
    }

    fn show_peers(mut self: Pin<&mut Self>, brought: Peers) {
        match brought {
            Peers::Found { region, country, all } => {
                let picked = pick_distinct(&all, 3);
                self.as_mut().set_peers_region(QString::from(&region));
                self.as_mut().set_peers_country(QString::from(&country));
                self.as_mut().set_peers_found(QString::from(&all.join("\n")));
                self.as_mut().set_peers_picked(QString::from(&picked.join("\n")));
                self.as_mut().set_peers_state(QString::from("found"));
            }
            Peers::Pick { region, countries, note } => {
                self.as_mut().set_peers_region(QString::from(&region));
                self.as_mut().set_countries(QString::from(&countries.join("\n")));
                self.as_mut().set_countries_note(QString::from(&note));
                self.as_mut().set_peers_state(QString::from("pick"));
            }
            Peers::Refused(text) => {
                self.as_mut().set_peers_refusal(QString::from(&text));
                self.as_mut().set_peers_state(QString::from("refused"));
            }
        }
    }

    pub fn look_relays(self: Pin<&mut Self>) {
        // Без страны искать «поближе» не у кого — сразу где угодно:
        // порядок всё равно расставит замер с этого устройства.
        let near = country_code().map(|code| nearby_countries(&code)).unwrap_or_default();
        self.ask_relays_near(near, true);
    }

    pub fn look_relays_in(self: Pin<&mut Self>, region: &QString) {
        // Область назвал человек: шире неё сами не ищем.
        self.ask_relays_near(region_countries(&region.to_string()), false);
    }

    fn ask_relays_near(mut self: Pin<&mut Self>, near: Vec<String>, widen: bool) {
        let Some(core) = account::core() else {
            self.as_mut().set_relays_refusal(QString::from(CLOSED));
            return self.set_relays_state(QString::from("refused"));
        };
        let ask = self.relays_ask.wrapping_add(1);
        self.as_mut().rust_mut().relays_ask = ask;
        self.as_mut().set_relays_state(QString::from("looking"));
        let qt_thread = self.qt_thread();
        let client = core.client.clone();
        std::thread::spawn(move || {
            let mut found = ask_relays(&client, near.clone());
            // Одного реле мало: несколько называют, чтобы делить след,
            // и одно этого не делает. Страна без годных реле — обычное дело.
            if widen && !near.is_empty() && found.as_ref().map_or(true, |relays| relays.len() < 2) {
                let _ = qt_thread.queue(move |nearby| {
                    if nearby.relays_ask == ask {
                        nearby.set_relays_state(QString::from("wider"));
                    }
                });
                let wider = ask_relays(&client, Vec::new());
                // Широкий заход заменяет узкий, только если нашёл больше:
                // одно близкое реле лучше, чем отказ «нигде ничего».
                if wider.as_ref().is_ok_and(|relays| relays.len() >= 2) || found.is_err() {
                    found = wider;
                }
            }
            let _ = qt_thread.queue(move |mut nearby| {
                if nearby.relays_ask != ask {
                    return;
                }
                match found {
                    Ok(relays) => {
                        let lines: Vec<String> = relays.iter().map(relay_line).collect();
                        nearby.as_mut().set_relays_found(QString::from(&lines.join("\n")));
                        nearby.as_mut().set_relays_state(QString::from("found"));
                    }
                    Err(text) => {
                        nearby.as_mut().set_relays_refusal(QString::from(&text));
                        nearby.as_mut().set_relays_state(QString::from("refused"));
                    }
                }
            });
        });
    }

    pub fn look_servers(mut self: Pin<&mut Self>) {
        let Some(core) = account::core() else {
            self.as_mut().set_servers_refusal(QString::from(CLOSED));
            return self.set_servers_state(QString::from("refused"));
        };
        let ask = self.servers_ask.wrapping_add(1);
        self.as_mut().rust_mut().servers_ask = ask;
        self.as_mut().set_servers_state(QString::from("looking"));
        let qt_thread = self.qt_thread();
        let client = core.client.clone();
        std::thread::spawn(move || {
            let found = match client.fetch_mail_servers() {
                Ok(servers) => Ok(servers
                    .iter()
                    .map(|server| {
                        // Пояснение — чужой текст: табуляции и переводы
                        // строк в нём сломали бы свою же запись.
                        format!("{}\t{}\t{}", server.host, server.account_url, server.note.replace(['\t', '\n'], " "))
                    })
                    .collect::<Vec<_>>()
                    .join("\n")),
                Err(RatatoskError::MailServerList { reason }) => {
                    Err(ratatosk_ffi::mail_server_list_refusal_text(reason))
                }
                Err(other) => Err(other.to_string()),
            };
            let _ = qt_thread.queue(move |mut nearby| {
                if nearby.servers_ask != ask {
                    return;
                }
                match found {
                    Ok(lines) => {
                        nearby.as_mut().set_servers_found(QString::from(&lines));
                        nearby.as_mut().set_servers_state(QString::from("found"));
                    }
                    Err(text) => {
                        nearby.as_mut().set_servers_refusal(QString::from(&text));
                        nearby.as_mut().set_servers_state(QString::from("refused"));
                    }
                }
            });
        });
    }

    pub fn forget_servers(mut self: Pin<&mut Self>) {
        let ask = self.servers_ask.wrapping_add(1);
        self.as_mut().rust_mut().servers_ask = ask;
        self.as_mut().set_servers_found(QString::default());
        self.as_mut().set_servers_state(QString::from("idle"));
    }

    pub fn forget(mut self: Pin<&mut Self>) {
        let (peers_ask, relays_ask) = (self.peers_ask.wrapping_add(1), self.relays_ask.wrapping_add(1));
        self.as_mut().rust_mut().peers_ask = peers_ask;
        self.as_mut().rust_mut().relays_ask = relays_ask;
        self.as_mut().set_peers_found(QString::default());
        self.as_mut().set_peers_picked(QString::default());
        self.as_mut().set_relays_found(QString::default());
        self.as_mut().set_peers_state(QString::from("idle"));
        self.as_mut().set_relays_state(QString::from("idle"));
    }
}

fn relay_line(relay: &FfiRelayCandidate) -> String {
    format!(
        "{}\t{}\t{}",
        relay.url.replace(['\t', '\n'], " "),
        relay.rtt_ms.map(|ms| ms.to_string()).unwrap_or_default(),
        relay.country.clone().unwrap_or_default().replace(['\t', '\n'], " ")
    )
}

/// Один заход к наблюдателю; пустой список стран — где угодно.
fn ask_relays(client: &RatatoskClient, countries: Vec<String>) -> Result<Vec<FfiRelayCandidate>, String> {
    match client.fetch_nostr_relays(countries) {
        Ok(found) if found.is_empty() => {
            Err(ratatosk_ffi::relay_list_refusal_text(FfiRelayListRefusal::NothingUsable))
        }
        Ok(found) => Ok(found),
        Err(RatatoskError::RelayList { reason }) => Err(ratatosk_ffi::relay_list_refusal_text(reason)),
        Err(other) => Err(other.to_string()),
    }
}

/// Перечень стран области. Отказ здесь обычное дело (у источника предел
/// запросов) и походу за самим списком не мешает — тогда перечень пуст,
/// и страну человек называет сам.
fn countries_of(client: &RatatoskClient, region: &str) -> Vec<String> {
    client.ygg_peer_countries(region.to_owned()).unwrap_or_default()
}

/// Выбор страны руками. Перечень не приехал — показываем страны области
/// из своей таблицы имён и говорим, что это догадка: без этого человек
/// с отказом источника (через Tor он обычен) остаётся перед пустым окном.
fn pick(client: &RatatoskClient, region: &str) -> Peers {
    match client.ygg_peer_countries(region.to_owned()) {
        Ok(countries) if !countries.is_empty() => {
            Peers::Pick { region: region.to_owned(), countries, note: String::new() }
        }
        answer => {
            let why = match answer {
                Err(RatatoskError::PeerList { reason }) => ratatosk_ffi::peer_list_refusal_text(reason),
                Err(other) => other.to_string(),
                Ok(_) => ratatosk_ffi::peer_list_refusal_text(FfiPeerListRefusal::FormatChanged),
            };
            let countries = known_countries(region);
            let note = if countries.is_empty() {
                why
            } else {
                format!(
                    "Настоящий перечень стран не приехал: {why} Ниже — страны области, как они обычно \
                     называются в списке; узлы есть не в каждой."
                )
            };
            Peers::Pick { region: region.to_owned(), countries, note }
        }
    }
}

/// Сначала перечень стран, потом список найденной: перечнем **сверяется**
/// догадка об имени страны. Имена расходятся, и промах по имени выглядел
/// бы как «узлов в вашей стране нет».
fn look(client: &RatatoskClient, region: &str, guess: Option<&str>) -> Peers {
    let countries = countries_of(client, region);
    let country = match guess {
        None => None,
        Some(guess) if countries.is_empty() => Some(guess.to_owned()),
        Some(guess) => match_country(guess, &countries),
    };
    let offer = |countries: Vec<String>| {
        if countries.is_empty() {
            pick(client, region)
        } else {
            Peers::Pick { region: region.to_owned(), countries, note: String::new() }
        }
    };
    match country {
        Some(country) => peers_of(client, region, &country).unwrap_or_else(|| offer(countries)),
        None => offer(countries),
    }
}

/// Узлы страны; `None` — страны с таким именем нет, выбирать человеку.
/// Отказ ядра отделён: его исправит не другая страна, а повтор позже.
fn peers_of(client: &RatatoskClient, region: &str, country: &str) -> Option<Peers> {
    match client.fetch_ygg_peers(region.to_owned(), country.to_owned()) {
        Ok(all) if all.is_empty() => None,
        Ok(all) => Some(Peers::Found { region: region.to_owned(), country: country.to_owned(), all }),
        Err(RatatoskError::PeerList { reason: FfiPeerListRefusal::NoSuchList }) => None,
        Err(RatatoskError::PeerList { reason }) => Some(Peers::Refused(ratatosk_ffi::peer_list_refusal_text(reason))),
        Err(other) => Some(Peers::Refused(other.to_string())),
    }
}

// --- География ------------------------------------------------------------------

/// Области чужого репозитория и их страны. Группировка — **их**,
/// а не географическая: Армения у них в Европе, Турция в `mena`.
/// Области `other` нет нарочно: там не страны, а оверлейные сети.
const REGIONS: &[(&str, &str)] = &[
    (
        "europe",
        "AL AD AM AT BY BE BA BG HR CY CZ DK EE FO FI FR GE DE GI GR GG HU IS IE IM IT JE \
         LV LI LT LU MT MD MC ME NL MK NO PL PT RO RU SM RS SK SI ES SJ SE CH UA GB VA XK",
    ),
    (
        "asia",
        "AF AZ BD BT BN KH CN HK IN ID JP KZ KP KR KG LA MO MY MV MN MM NP PK PH SG LK TW \
         TJ TH TL TM UZ VN",
    ),
    ("mena", "DZ BH EG IR IQ IL JO KW LB LY MA OM PS QA SA SD SY TN TR AE EH YE"),
    (
        "africa",
        "AO BJ BW BF BI CM CV CF TD KM CD CG CI DJ GQ ER ET GA GM GH GN GW KE LS LR MG MW \
         ML MR MU MZ NA NE NG RE RW SH ST SN SC SL SO SS ZA SZ TZ TG UG ZM ZW YT",
    ),
    (
        "north-america",
        "AG AI AW BB BL BM BS BZ CA CR CU CW DM DO GD GL GP GT HN HT JM KN KY LC MF MQ MS \
         MX NI PA PR SV SX TC TT US VC VG VI",
    ),
    ("south-america", "AR BO BR CL CO EC FK GF GY PE PY SR UY VE"),
    ("oceania", "AS AU CK FJ FM GU KI MH MP NC NF NR NU NZ PF PG PN PW SB TK TO TV VU WF WS"),
];

/// Как страна называется файлом в репозитории: код и имя строчными через
/// дефис. Не все страны мира — те, что там бывают, и соседи с запасом.
/// Промах не беда: имя сверяется с настоящим перечнем области, и не
/// совпавшее просто уводит человека к выбору руками.
const FILE_NAMES: &str = "\
AL albania;AD andorra;AM armenia;AT austria;AZ azerbaijan;AU australia;AR argentina;BY belarus;\
BE belgium;BA bosnia-and-herzegovina;BG bulgaria;BR brazil;BD bangladesh;CA canada;CL chile;\
CN china;CO colombia;HR croatia;CY cyprus;CZ czechia;DK denmark;EE estonia;EG egypt;FI finland;\
FR france;GE georgia;DE germany;GR greece;HK hong-kong;HU hungary;IS iceland;IN india;\
ID indonesia;IR iran;IQ iraq;IE ireland;IL israel;IT italy;JP japan;KZ kazakhstan;KG kyrgyzstan;\
KR south-korea;KP north-korea;LV latvia;LI liechtenstein;LT lithuania;LU luxembourg;MO macao;\
MY malaysia;MT malta;MX mexico;MD moldova;MN mongolia;ME montenegro;MA morocco;NL netherlands;\
NZ new-zealand;MK north-macedonia;NO norway;PK pakistan;PE peru;PH philippines;PL poland;\
PT portugal;RO romania;RU russia;SA saudi-arabia;RS serbia;SG singapore;SK slovakia;SI slovenia;\
ZA south-africa;ES spain;SE sweden;CH switzerland;TW taiwan;TJ tajikistan;TH thailand;TR turkey;\
TM turkmenistan;UA ukraine;AE united-arab-emirates;GB united-kingdom;US united-states;\
UY uruguay;UZ uzbekistan;VE venezuela;VN vietnam";

/// Код страны из настроек системы: `ru_RU.UTF-8` → `RU`.
///
/// Это язык и формат, а не местоположение: человек с русской системой
/// за границей получит узлы не там, где сидит, — потому страна и область
/// в окне выбираются и руками.
pub fn country_code() -> Option<String> {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .find_map(|value| code_of_locale(&value))
}

fn code_of_locale(locale: &str) -> Option<String> {
    let territory = locale.split(['.', '@']).next()?.split('_').nth(1)?;
    (territory.len() == 2 && territory.bytes().all(|byte| byte.is_ascii_alphabetic()))
        .then(|| territory.to_ascii_uppercase())
}

fn region_of(code: &str) -> Option<&'static str> {
    REGIONS.iter().find(|(_, codes)| codes.split(' ').any(|known| known == code)).map(|(region, _)| *region)
}

/// Коды стран области.
fn region_countries(region: &str) -> Vec<String> {
    REGIONS
        .iter()
        .find(|(name, _)| *name == region)
        .map(|(_, codes)| codes.split(' ').map(str::to_owned).collect())
        .unwrap_or_default()
}

/// Страны области, чьи имена файлов мы знаем, — запасной перечень.
fn known_countries(region: &str) -> Vec<String> {
    let mut names: Vec<String> = region_countries(region).iter().filter_map(|code| country_file(code)).collect();
    names.sort();
    names
}

fn country_file(code: &str) -> Option<String> {
    FILE_NAMES.split(';').find_map(|pair| pair.strip_prefix(code)?.strip_prefix(' ').map(str::to_owned))
}

/// Страны, которые стоит спросить про реле: своя и соседи по области.
fn nearby_countries(code: &str) -> Vec<String> {
    let mut countries = vec![code.to_owned()];
    if let Some(region) = region_of(code) {
        let mates = REGIONS.iter().find(|(name, _)| *name == region).map_or("", |(_, codes)| codes);
        countries.extend(mates.split(' ').filter(|mate| *mate != code).map(str::to_owned));
    }
    countries
}

/// Какое из настоящих имён перечня похоже на догадку: точное совпадение,
/// потом приставка в обе стороны, потом первое слово.
fn match_country(guess: &str, countries: &[String]) -> Option<String> {
    let head = |name: &str| name.split('-').next().unwrap_or_default().to_owned();
    countries
        .iter()
        .find(|name| *name == guess)
        .or_else(|| countries.iter().find(|name| name.starts_with(guess) || guess.starts_with(name.as_str())))
        .or_else(|| countries.iter().find(|name| head(name) == head(guess)))
        .cloned()
}

/// До `limit` узлов **разных владельцев**, в порядке источника: три записи
/// одного оператора — это один узел и ни одного запасного.
fn pick_distinct(peers: &[String], limit: usize) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    let mut picked = Vec::new();
    for uri in peers {
        let Some(owner) = owner_of(uri) else { continue };
        if seen.contains(&owner) {
            continue;
        }
        seen.push(owner);
        picked.push(uri.clone());
        if picked.len() == limit {
            break;
        }
    }
    picked
}

/// Кому, по-нашему, принадлежит узел: два последних слова имени или сам
/// адрес. Правило приблизительное: `example.co.uk` сольётся в `co.uk`.
/// По хосту выходило хуже — `ygg1.mk16.de` и `ygg2.mk16.de` считались
/// двумя владельцами.
fn owner_of(uri: &str) -> Option<String> {
    let host = host_of(uri)?;
    let address = host.contains(':') || host.bytes().all(|byte| byte.is_ascii_digit() || byte == b'.');
    if address {
        return Some(host);
    }
    let parts: Vec<&str> = host.split('.').collect();
    Some(if parts.len() >= 2 { parts[parts.len() - 2..].join(".") } else { host })
}

/// Хост из `tcp://узел:порт?key=…`; у IPv6 в скобках порт не отрезается
/// по двоеточию внутри адреса.
fn host_of(uri: &str) -> Option<String> {
    let rest = uri.split_once("://")?.1;
    let host_port = rest.split(['/', '?']).next()?;
    let host = match host_port.strip_prefix('[') {
        Some(bracketed) => bracketed.split(']').next()?,
        None => host_port.split(':').next()?,
    };
    (!host.is_empty()).then(|| host.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn country_comes_from_locale() {
        assert_eq!(code_of_locale("ru_RU.UTF-8").as_deref(), Some("RU"));
        assert_eq!(code_of_locale("de_AT@euro").as_deref(), Some("AT"));
        assert_eq!(code_of_locale("C"), None);
        assert_eq!(code_of_locale("en"), None);
        assert_eq!(code_of_locale("C.UTF-8"), None);
    }

    #[test]
    fn region_follows_the_repository_not_geography() {
        assert_eq!(region_of("AM"), Some("europe"));
        assert_eq!(region_of("TR"), Some("mena"));
        assert_eq!(region_of("ZZ"), None);
    }

    #[test]
    fn file_names() {
        assert_eq!(country_file("RU").as_deref(), Some("russia"));
        assert_eq!(country_file("GB").as_deref(), Some("united-kingdom"));
        assert_eq!(country_file("HK").as_deref(), Some("hong-kong"));
        assert_eq!(country_file("ZZ"), None);
        // Каждая названная страна есть в таблице областей.
        for pair in FILE_NAMES.split(';') {
            let code = pair.split(' ').next().unwrap();
            assert!(region_of(code).is_some(), "{code} нет в областях");
        }
    }

    #[test]
    fn guess_is_checked_against_the_real_list() {
        let countries = lines(&["czech-republic", "germany", "united-kingdom"]);
        assert_eq!(match_country("germany", &countries).as_deref(), Some("germany"));
        assert_eq!(match_country("czechia", &countries), None);
        assert_eq!(match_country("czech", &countries).as_deref(), Some("czech-republic"));
        assert_eq!(match_country("united-states", &countries).as_deref(), Some("united-kingdom"));
        assert_eq!(match_country("france", &countries), None);
    }

    #[test]
    fn picks_different_owners_in_source_order() {
        let peers = lines(&[
            "tcp://ygg1.mk16.de:1337?key=aa",
            "tls://ygg2.mk16.de:1338",
            "tcp://ip4.nerdvm.mywire.org:9001",
            "tcp://ip6.nerdvm.mywire.org:9001",
            "tls://[2001:db8::1]:9001",
            "tcp://203.0.113.7:9001",
            "мусор",
        ]);
        assert_eq!(
            pick_distinct(&peers, 3),
            lines(&["tcp://ygg1.mk16.de:1337?key=aa", "tcp://ip4.nerdvm.mywire.org:9001", "tls://[2001:db8::1]:9001"])
        );
        assert_eq!(owner_of("tcp://203.0.113.7:9001").as_deref(), Some("203.0.113.7"));
        assert_eq!(owner_of("tls://[2001:db8::1]:9001").as_deref(), Some("2001:db8::1"));
    }

    #[test]
    fn fallback_countries_belong_to_the_region() {
        let europe = known_countries("europe");
        assert!(europe.contains(&"germany".to_owned()) && europe.contains(&"russia".to_owned()));
        assert!(!europe.contains(&"japan".to_owned()));
        assert!(europe.windows(2).all(|pair| pair[0] < pair[1]), "по алфавиту");
        assert!(known_countries("нет такой").is_empty());
        assert!(region_countries("asia").contains(&"KR".to_owned()));
    }

    #[test]
    fn neighbours_start_with_own_country() {
        let near = nearby_countries("KR");
        assert_eq!(near[0], "KR");
        assert!(near.contains(&"JP".to_owned()) && !near.contains(&"DE".to_owned()));
        assert_eq!(near.iter().filter(|code| *code == "KR").count(), 1);
        assert_eq!(nearby_countries("ZZ"), lines(&["ZZ"]));
    }
}
