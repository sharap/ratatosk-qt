//! Наполняет два каталога данных перепиской друг с другом — чтобы пробе
//! было что показать. Запуск: `ratatosk-qt --seed <каталог A> <каталог B>`.

use std::{sync::Arc, thread::sleep, time::Duration};

use ratatosk_ffi::{AccountRegistry, RatatoskClient};

fn open(root: &str, label: &str) -> (Arc<AccountRegistry>, Arc<RatatoskClient>) {
    std::fs::create_dir_all(root).expect("каталог данных");
    let registry = AccountRegistry::open(root.to_owned()).expect("реестр");
    let account = match registry.list().expect("список").into_iter().next() {
        Some(account) => account,
        None => registry.create(label.to_owned()).expect("аккаунт"),
    };
    let client = registry.open_account(account.id, None, None, label.to_owned()).expect("ядро");
    crate::account::enable_lan(&client).expect("локальная сеть");
    client.network_changed().expect("сеть");
    (registry, client)
}

pub fn run(a: &str, b: &str, bulk: usize) {
    let (_keep_a, alice) = open(a, "Алиса");
    let (_keep_b, bob) = open(b, "Борис");

    alice.add_contact(bob.my_contact_uri(), true).expect("контакт у Алисы");
    bob.add_contact(alice.my_contact_uri(), true).expect("контакт у Бориса");
    sleep(Duration::from_secs(1));

    let to_bob = alice.contacts().expect("контакты")[0].chat_id.clone();
    let to_alice = bob.contacts().expect("контакты")[0].chat_id.clone();
    let lines = [
        (true, "Привет! Это проба окна на Qt."),
        (false, "Вижу. Список чатов и переписка идут из ядра напрямую?"),
        (true, "Да, без uniffi и JNA: ядро — обычный крейт Rust."),
        (false, "А длинное сообщение переносится? Проверим на строке подлиннее, чтобы пузырь упёрся в свою наибольшую ширину и перенёс текст."),
        (true, "Переносится 👍"),
    ];
    for (from_alice, line) in lines {
        let (client, chat) = if from_alice { (&alice, &to_bob) } else { (&bob, &to_alice) };
        client.send_text(chat.clone(), line.to_owned()).expect("отправка");
        sleep(Duration::from_millis(700));
    }
    // Длинная переписка для замера прокрутки: строки разной длины.
    const WORDS: [&str; 8] = ["белка", "несёт", "весть", "по", "стволу", "ясеня", "вверх", "вниз"];
    for at in 0..bulk {
        let line = (0..1 + (at * 7) % 23).map(|w| WORDS[(at + w) % 8]).collect::<Vec<_>>().join(" ");
        let (client, chat) = if at % 3 == 0 { (&bob, &to_alice) } else { (&alice, &to_bob) };
        client.send_text(chat.clone(), format!("{at}: {line}")).expect("отправка");
        sleep(Duration::from_millis(40));
    }
    sleep(Duration::from_secs(3));
    let statuses = |client: &RatatoskClient, chat: &Vec<u8>| -> Vec<String> {
        client.messages(chat.clone(), 50).unwrap_or_default().iter()
            .filter(|m| m.mine).map(|m| format!("{:?}", m.status)).collect()
    };
    println!("локальная сеть: Алиса {:?}, Борис {:?}",
        alice.transport_ready(ratatosk_ffi::FfiTransport::Lan), bob.transport_ready(ratatosk_ffi::FfiTransport::Lan));
    println!("статусы Алисы: {:?}", statuses(&alice, &to_bob));
    println!("у Алисы {} сообщ., у Бориса {}",
        alice.messages(to_bob, 50).map_or(0, |m| m.len()),
        bob.messages(to_alice, 50).map_or(0, |m| m.len()));
}
