//! Второй экран телефона (§13.4): своей базы и ключей нет, каждая команда
//! уходит телефону, каждый ответ приходит событием.
//!
//! Моделям окна нужны ответы сразу, а не «когда приедет», поэтому здесь
//! живёт память о том, что телефон уже рассказал: список чатов, окна
//! переписки, лица, превью, состав групп. Запрос отдаёт то, что есть,
//! и, если этого ещё не спрашивали, просит телефон; ответ приходит событием,
//! память пополняется, а модели узнают об этом тем же путём, каким узнают
//! о событиях полного клиента.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};

use ratatosk_ffi::companion::{
    CompanionObserver, FfiCompanionAttachment, FfiCompanionChat, FfiCompanionEvent, FfiCompanionMember,
    FfiCompanionMessage, RatatoskCompanion,
};
use ratatosk_ffi::{
    FfiAnomalies, FfiContact, FfiEvent, FfiFile, FfiGroup, FfiGroupMember, FfiMessage, FfiReachability,
    FfiReaction, FfiSharedContact,
};

/// Ключ своего лица в памяти о лицах: у чатов он — их идентификатор.
const ME: &[u8] = &[];

#[derive(Default)]
struct State {
    linked: bool,
    chats: Vec<FfiCompanionChat>,
    chats_asked: bool,
    /// Окна переписки по чатам, от старых к новым.
    history: HashMap<Vec<u8>, Vec<FfiCompanionMessage>>,
    /// Сколько последних сообщений чата уже просили у телефона.
    history_asked: HashMap<Vec<u8>, u32>,
    avatars: HashMap<Vec<u8>, Option<Vec<u8>>>,
    avatars_asked: HashSet<Vec<u8>>,
    previews: HashMap<Vec<u8>, Option<Vec<u8>>>,
    previews_asked: HashSet<Vec<u8>>,
    members: HashMap<Vec<u8>, Vec<FfiCompanionMember>>,
    members_asked: HashSet<Vec<u8>>,
}

pub struct Companion {
    pub handle: Arc<RatatoskCompanion>,
    /// Идентификатор устройства в hex — им помечены сопряжение и настройки.
    pub id: String,
    state: Mutex<State>,
}

/// Подписчики на сырые события второго экрана: то, чему у полного клиента
/// нет пары (подключился, файл выложен, приём встал). `false` — убрать.
type RawSubscriber = Box<dyn Fn(&FfiCompanionEvent) -> bool + Send>;
static RAW: Mutex<Vec<RawSubscriber>> = Mutex::new(Vec::new());

pub fn subscribe(subscriber: impl Fn(&FfiCompanionEvent) -> bool + Send + 'static) {
    RAW.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).push(Box::new(subscriber));
}

struct Observer(std::sync::Weak<Companion>);

impl CompanionObserver for Observer {
    // Зовётся с потока ядра.
    fn on_event(&self, event: FfiCompanionEvent) {
        let Some(companion) = self.0.upgrade() else { return };
        let told = companion.absorb(&event);
        RAW.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).retain(|subscriber| subscriber(&event));
        for event in told {
            crate::account::dispatch(&event);
        }
    }
}

/// «Что-то про чаты и людей изменилось» — словами событий полного клиента:
/// модели перечитывают список по любому из них.
fn chats_changed() -> FfiEvent {
    FfiEvent::ContactChanged { peer_ik: Vec::new() }
}

/// «Переписка этого чата изменилась».
fn history_changed(chat_id: &[u8]) -> FfiEvent {
    FfiEvent::MessagesDeleted { chat_id: chat_id.to_vec(), msg_ids: Vec::new() }
}

impl Companion {
    pub fn open(handle: Arc<RatatoskCompanion>) -> Arc<Companion> {
        let id = crate::account::to_hex(&handle.device_id());
        let companion = Arc::new(Companion { handle, id, state: Mutex::default() });
        companion.handle.set_observer(Arc::new(Observer(Arc::downgrade(&companion))));
        companion
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn linked(&self) -> bool {
        self.state().linked
    }

    /// Кладёт событие в память и говорит, о чём рассказать моделям.
    fn absorb(&self, event: &FfiCompanionEvent) -> Vec<FfiEvent> {
        let mut state = self.state();
        match event {
            FfiCompanionEvent::Linked => {
                state.linked = true;
                // Телефон мог измениться, пока связи не было: спросить заново.
                state.chats_asked = false;
                state.history_asked.clear();
                state.avatars_asked.clear();
                state.members_asked.clear();
                vec![chats_changed()]
            }
            FfiCompanionEvent::Unlinked | FfiCompanionEvent::Revoked => {
                state.linked = false;
                vec![chats_changed()]
            }
            FfiCompanionEvent::Chats { chats, .. } => {
                state.chats = chats.clone();
                vec![chats_changed()]
            }
            FfiCompanionEvent::ChatsChanged | FfiCompanionEvent::GroupCreated { .. } => {
                // Сам список не приехал — только весть о перемене.
                drop(state);
                let _ = self.handle.chats();
                Vec::new()
            }
            FfiCompanionEvent::History { chat_id, page, .. } => {
                state.history.insert(chat_id.clone(), page.clone());
                vec![history_changed(chat_id)]
            }
            FfiCompanionEvent::Arrived { message } => {
                let window = state.history.entry(message.chat_id.clone()).or_default();
                if !window.iter().any(|known| known.msg_id == message.msg_id) {
                    window.push(message.clone());
                }
                if let Some(chat) = state.chats.iter_mut().find(|chat| chat.chat_id == message.chat_id) {
                    chat.last_text = message.body.clone();
                    chat.last_ms = message.wall_ms;
                }
                vec![FfiEvent::MessageReceived { chat_id: message.chat_id.clone(), msg_id: message.msg_id.clone() }]
            }
            FfiCompanionEvent::StatusChanged { msg_id, status } => {
                for message in state.history.values_mut().flatten().filter(|message| &message.msg_id == msg_id) {
                    message.status = Some(status.clone());
                }
                vec![FfiEvent::StatusChanged { msg_id: msg_id.clone(), status: status.clone() }]
            }
            FfiCompanionEvent::Gone { chat_id, msg_ids } => {
                if let Some(window) = state.history.get_mut(chat_id) {
                    window.retain(|message| !msg_ids.contains(&message.msg_id));
                }
                vec![history_changed(chat_id)]
            }
            FfiCompanionEvent::Edited { message } => {
                if let Some(known) = state
                    .history
                    .get_mut(&message.chat_id)
                    .and_then(|window| window.iter_mut().find(|known| known.msg_id == message.msg_id))
                {
                    *known = message.clone();
                }
                vec![FfiEvent::MessageEdited { chat_id: message.chat_id.clone(), msg_id: message.msg_id.clone() }]
            }
            FfiCompanionEvent::Reacted { chat_id, msg_id, reactions } => {
                if let Some(known) = state
                    .history
                    .get_mut(chat_id)
                    .and_then(|window| window.iter_mut().find(|known| &known.msg_id == msg_id))
                {
                    known.reactions = reactions.clone();
                }
                // Автора реакции телефон не называет.
                vec![FfiEvent::ReactionChanged {
                    chat_id: chat_id.clone(),
                    msg_id: msg_id.clone(),
                    author_ik: Vec::new(),
                }]
            }
            FfiCompanionEvent::FileProgress { file_id, have_chunks, chunk_total, accepted } => {
                for file in state
                    .history
                    .values_mut()
                    .flatten()
                    .flat_map(|message| message.files.iter_mut())
                    .filter(|file| &file.file_id == file_id)
                {
                    file.have_chunks = *have_chunks;
                    file.accepted = *accepted;
                }
                vec![FfiEvent::FileProgress { file_id: file_id.clone(), received: *have_chunks, total: *chunk_total }]
            }
            FfiCompanionEvent::FilesSent { file_ids } => file_ids
                .iter()
                .map(|file_id| FfiEvent::FileProgress { file_id: file_id.clone(), received: 1, total: 1 })
                .collect(),
            FfiCompanionEvent::FileGone { file_id } => vec![FfiEvent::FileGone { file_id: file_id.clone() }],
            FfiCompanionEvent::FilePreview { file_id, bytes } => {
                state.previews.insert(file_id.clone(), bytes.clone());
                // Превью спрашивает строка переписки: пусть перерисуется.
                vec![FfiEvent::MessageEdited { chat_id: Vec::new(), msg_id: Vec::new() }]
            }
            FfiCompanionEvent::Avatar { chat_id, bytes, .. } => {
                state.avatars.insert(chat_id.clone().unwrap_or_default(), bytes.clone());
                drop(state);
                crate::avatars::clear();
                vec![if chat_id.is_some() { chats_changed() } else { FfiEvent::OwnAvatarChanged }]
            }
            FfiCompanionEvent::AvatarChanged { chat_id, .. } => {
                // Прежнее лицо устарело: спросим снова при следующем показе.
                let key = chat_id.clone().unwrap_or_default();
                state.avatars.remove(&key);
                state.avatars_asked.remove(&key);
                drop(state);
                crate::avatars::clear();
                vec![if chat_id.is_some() { chats_changed() } else { FfiEvent::OwnAvatarChanged }]
            }
            FfiCompanionEvent::Members { chat_id, members } => {
                state.members.insert(chat_id.clone(), members.clone());
                vec![FfiEvent::GroupMembershipChanged { chat_id: chat_id.clone() }]
            }
            FfiCompanionEvent::Refused { reason } => vec![FfiEvent::CommandRefused { reason: reason.clone() }],
            _ => Vec::new(),
        }
    }

    // --- Запросы: что есть в памяти, а чего нет — просим ----------------------

    fn chats(&self) -> Vec<FfiCompanionChat> {
        let mut state = self.state();
        if !state.chats_asked {
            state.chats_asked = true;
            drop(state);
            let _ = self.handle.chats();
            return self.state().chats.clone();
        }
        state.chats.clone()
    }

    pub fn contacts(&self) -> Vec<FfiContact> {
        self.chats().into_iter().filter(|chat| !chat.is_group).map(contact_of).collect()
    }

    pub fn groups(&self) -> Vec<FfiGroup> {
        let chats = self.chats();
        let state = self.state();
        chats
            .into_iter()
            .filter(|chat| chat.is_group)
            .map(|chat| {
                let members = state.members.get(&chat.chat_id).cloned().unwrap_or_default();
                FfiGroup {
                    // Создатель ли я, второй экран узнаёт из состава.
                    mine: members.iter().any(|member| member.mine && member.owner),
                    members: members
                        .into_iter()
                        // Ключ участника границу устройства не пересекает:
                        // его место занимает идентификатор личного чата.
                        .map(|member| FfiGroupMember { ik: member.chat_id, name: member.name, mine: member.mine })
                        .collect(),
                    chat_id: chat.chat_id,
                    title: chat.title,
                    created_ms: 0,
                    joined: chat.joined,
                    avatar_ms: chat.avatar_ms,
                    free_slots: u32::MAX,
                    channel: None,
                }
            })
            .collect()
    }

    /// Просит состав группы, если его ещё не спрашивали.
    pub fn want_members(&self, chat_id: &[u8]) {
        if self.state().members_asked.insert(chat_id.to_vec()) {
            let _ = self.handle.members(chat_id.to_vec());
        }
    }

    /// Последнее сообщение чата так, как его знает список телефона.
    pub fn last_of(&self, chat_id: &[u8]) -> Option<(String, u64)> {
        let state = self.state();
        // Уже приехавшая переписка свежее списка: телефон присылает его реже.
        if let Some(last) = state.history.get(chat_id).and_then(|window| window.last()) {
            let line = if last.body.is_empty() && !last.files.is_empty() {
                last.files.iter().map(|file| file.name.as_str()).collect::<Vec<_>>().join(", ")
            } else {
                last.body.clone()
            };
            return Some((line, last.wall_ms));
        }
        state
            .chats
            .iter()
            .find(|chat| chat.chat_id == chat_id)
            .filter(|chat| chat.last_ms > 0)
            .map(|chat| (chat.last_text.clone(), chat.last_ms))
    }

    pub fn messages(&self, chat_id: &[u8], limit: u32) -> Vec<FfiMessage> {
        let mut state = self.state();
        // Телефон отвечает целым окном: просим, когда нужно больше прежнего.
        if state.history_asked.get(chat_id).copied().unwrap_or(0) < limit {
            state.history_asked.insert(chat_id.to_vec(), limit);
            drop(state);
            let _ = self.handle.history(chat_id.to_vec(), limit, None);
            state = self.state();
        }
        let window = state.history.get(chat_id).map(Vec::as_slice).unwrap_or_default();
        let skip = window.len().saturating_sub(limit as usize);
        window[skip..].iter().map(message_of).collect()
    }

    pub fn message(&self, msg_id: &[u8]) -> Option<FfiMessage> {
        self.state().history.values().flatten().find(|message| message.msg_id == msg_id).map(message_of)
    }

    /// Запись о вложении — её размеры нужны, чтобы забрать файл с телефона.
    pub fn attachment(&self, file_id: &[u8]) -> Option<FfiCompanionAttachment> {
        self.state()
            .history
            .values()
            .flatten()
            .flat_map(|message| message.files.iter())
            .find(|file| file.file_id == file_id)
            .cloned()
    }

    /// Лицо чата; с пустым идентификатором — своё. `None` — ещё не приехало
    /// (и тогда оно запрошено) либо его нет.
    pub fn avatar(&self, chat_id: &[u8]) -> Option<Vec<u8>> {
        let mut state = self.state();
        if let Some(known) = state.avatars.get(chat_id) {
            return known.clone();
        }
        if state.avatars_asked.insert(chat_id.to_vec()) {
            drop(state);
            let _ = self.handle.avatar((chat_id != ME).then(|| chat_id.to_vec()));
        }
        None
    }

    pub fn forget_avatar(&self, chat_id: &[u8]) {
        let mut state = self.state();
        state.avatars.remove(chat_id);
        state.avatars_asked.remove(chat_id);
    }

    pub fn preview(&self, file_id: &[u8]) -> Option<Vec<u8>> {
        let mut state = self.state();
        if let Some(known) = state.previews.get(file_id) {
            return known.clone();
        }
        if state.previews_asked.insert(file_id.to_vec()) {
            drop(state);
            // Не вышло — пусть следующий показ спросит снова.
            if self.handle.preview(file_id.to_vec()).is_err() {
                self.state().previews_asked.remove(file_id);
            }
        }
        None
    }
}

// --- Перевод записей второго экрана в записи полного клиента ------------------

fn contact_of(chat: FfiCompanionChat) -> FfiContact {
    FfiContact {
        // У второго экрана ключ собеседника границу устройства не
        // пересекает: его место занимает идентификатор чата.
        peer_ik: chat.chat_id.clone(),
        chat_id: chat.chat_id,
        fingerprint: String::new(),
        display_name: chat.title,
        local_name: None,
        verified: chat.verified,
        seen_on_lan: false,
        seen_on_bt: false,
        has_avatar: chat.avatar_ms > 0,
        onion: None,
        chatmail: None,
        ygg: None,
        nostr_relays: Vec::new(),
        card_version: 0,
        added_ms: chat.last_ms,
        reachability: FfiReachability { rungs: Vec::new(), route: None, rising: None, waiting_notice: ratatosk_ffi::waiting_notice() },
        direct_channel: None,
        anomalies: FfiAnomalies { unknown_session: 0, bad_tag: 0, malformed: 0, handshake_replay: 0, total: 0 },
    }
}

fn file_of(file: &FfiCompanionAttachment, mine: bool) -> FfiFile {
    FfiFile {
        file_id: file.file_id.clone(),
        name: file.name.clone(),
        size_bytes: file.size_bytes,
        incoming: !mine,
        accepted: file.accepted,
        complete: file.have_chunks == file.chunk_total,
        received_chunks: file.have_chunks,
        chunk_total: file.chunk_total,
        chunk_bytes: u32::try_from(file.chunk_bytes).unwrap_or(u32::MAX),
        has_preview: file.has_preview,
    }
}

fn message_of(message: &FfiCompanionMessage) -> FfiMessage {
    FfiMessage {
        msg_id: message.msg_id.clone(),
        body: message.body.clone(),
        mine: message.mine,
        author: message.author.clone(),
        in_the_channel: None,
        author_ik: None,
        wall_ms: message.wall_ms,
        status: message.status.clone(),
        edited_at_ms: message.edited_at_ms,
        forwarded: message.forwarded,
        reactions: message
            .reactions
            .iter()
            .map(|reaction| FfiReaction { emoji: reaction.emoji.clone(), author_ik: Vec::new(), mine: reaction.mine })
            .collect(),
        files: message.files.iter().map(|file| file_of(file, message.mine)).collect(),
        reply_to: message.reply_to.clone(),
        shared_contact: message.shared.as_ref().map(|shared| FfiSharedContact {
            peer_ik: shared.chat_id.clone().unwrap_or_default(),
            display_name: shared.name.clone(),
            // Отпечатка здесь нет: сверять на втором экране нечего.
            fingerprint: String::new(),
            already_known: shared.chat_id.is_some(),
            mine: message.mine,
        }),
    }
}
