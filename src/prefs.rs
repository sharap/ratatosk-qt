//! Настройки приложения, которым не место в зашифрованной базе: они нужны
//! до того, как аккаунт открыт (кого открывали в прошлый раз, спрашивать
//! ли PIN). Секретов здесь нет и быть не должно.
//!
//! Файл `prefs.tsv` в каталоге данных: строка — «ключ, табуляция, значение».

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

static PREFS: Mutex<Option<BTreeMap<String, String>>> = Mutex::new(None);

fn path() -> PathBuf {
    crate::account::root().join("prefs.tsv")
}

fn escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n")
}

fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

fn parse(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(key, value)| (key.to_owned(), unescape(value)))
        .collect()
}

fn render(prefs: &BTreeMap<String, String>) -> String {
    prefs.iter().map(|(key, value)| format!("{key}\t{}\n", escape(value))).collect()
}

fn with<T>(act: impl FnOnce(&mut BTreeMap<String, String>) -> T) -> T {
    let mut guard = PREFS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let prefs = guard
        .get_or_insert_with(|| parse(&std::fs::read_to_string(path()).unwrap_or_default()));
    act(prefs)
}

pub fn get(key: &str) -> Option<String> {
    with(|prefs| prefs.get(key).cloned())
}

/// `None` стирает ключ. Запись — через временный файл и переименование:
/// оборванная запись не оставит половину настроек.
pub fn set(key: &str, value: Option<&str>) {
    let text = with(|prefs| {
        match value {
            Some(value) => prefs.insert(key.to_owned(), value.to_owned()),
            None => prefs.remove(key),
        };
        render(prefs)
    });
    let path = path();
    let draft = path.with_extension("tsv.new");
    let written = std::fs::write(&draft, text).and_then(|()| std::fs::rename(&draft, &path));
    if let Err(error) = written {
        eprintln!("настройки не записались ({}): {error}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_survive_a_round_trip() {
        let mut prefs = BTreeMap::new();
        prefs.insert("name.ab".to_owned(), "Имя\tс табом\nи строкой \\ вот".to_owned());
        prefs.insert("last".to_owned(), "ab".to_owned());
        assert_eq!(parse(&render(&prefs)), prefs);
    }
}
