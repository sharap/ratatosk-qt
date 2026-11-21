//! Разметка сообщений: Markdown → то подмножество HTML, которое понимает
//! `Text.StyledText` в Qt Quick.
//!
//! Текст сообщения — чужие данные, поэтому HTML здесь только **наш**: всё,
//! что пришло, экранируется, а теги пишет этот модуль. `<img>` он не пишет
//! никогда: картинка по ссылке — это запрос в сеть без ведома человека,
//! и адрес собеседник выбирает сам. Ссылки — только `http`, `https`
//! и `mailto`; открывает их окно, спросив человека.

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

/// Границы спойлера `||текст||` на время разбора: в чужом тексте этих
/// знаков из области частного использования быть не должно, а если есть —
/// они вычищаются до разбора.
const SPOILER_OPEN: char = '\u{E000}';
const SPOILER_CLOSE: char = '\u{E001}';

/// Чем закрыт спойлер, пока его не открыли.
const VEIL: char = '▒';

fn mark_spoilers(text: &str) -> String {
    let clean: String = text.chars().filter(|c| *c != SPOILER_OPEN && *c != SPOILER_CLOSE).collect();
    let mut out = String::with_capacity(clean.len());
    let mut rest = clean.as_str();
    while let Some(start) = rest.find("||") {
        let after = &rest[start + 2..];
        // Спойлер не пуст и не уходит на другую строку.
        match after.find("||") {
            Some(end) if end > 0 && !after[..end].contains('\n') => {
                out.push_str(&rest[..start]);
                out.push(SPOILER_OPEN);
                out.push_str(&after[..end]);
                out.push(SPOILER_CLOSE);
                rest = &after[end + 2..];
            }
            _ => {
                out.push_str(&rest[..start + 2]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

fn parser(marked: &str) -> Parser<'_> {
    Parser::new_ext(marked, Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES)
}

/// Есть ли в тексте спойлер — окну, чтобы знать, предлагать ли открыть.
pub fn has_spoiler(text: &str) -> bool {
    mark_spoilers(text).contains(SPOILER_OPEN)
}

fn safe_link(url: &str) -> bool {
    let lower = url.trim_start().to_ascii_lowercase();
    lower.starts_with("https://") || lower.starts_with("http://") || lower.starts_with("mailto:")
}

struct Html {
    out: String,
    reveal: bool,
    in_spoiler: bool,
    /// Вложенность списков: `Some(n)` — нумерованный, следующий номер `n`.
    lists: Vec<Option<u64>>,
    quotes: usize,
    in_code_block: bool,
    /// Открыта ли ссылка тегом `<a>`; небезопасная идёт простым текстом.
    links: Vec<bool>,
    in_table_row_cells: usize,
}

impl Html {
    fn escape_char(&mut self, c: char) {
        match c {
            SPOILER_OPEN => self.in_spoiler = true,
            SPOILER_CLOSE => self.in_spoiler = false,
            _ if self.in_spoiler && !self.reveal && !c.is_whitespace() => self.out.push(VEIL),
            '&' => self.out.push_str("&amp;"),
            '<' => self.out.push_str("&lt;"),
            '>' => self.out.push_str("&gt;"),
            '"' => self.out.push_str("&quot;"),
            '\n' => self.out.push_str("<br>"),
            ' ' if self.in_code_block => self.out.push_str("&nbsp;"),
            _ => self.out.push(c),
        }
    }

    fn escape(&mut self, text: &str) {
        for c in text.chars() {
            self.escape_char(c);
        }
    }

    /// Простой текст: голые адреса в нём становятся ссылками.
    fn text(&mut self, text: &str) {
        if !self.links.is_empty() || self.in_code_block {
            return self.escape(text);
        }
        let mut rest = text;
        while let Some(start) = ["https://", "http://"].iter().filter_map(|scheme| rest.find(scheme)).min() {
            let tail = &rest[start..];
            let mut end = tail
                .find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"' | SPOILER_OPEN | SPOILER_CLOSE))
                .unwrap_or(tail.len());
            // Точка или скобка в конце — знак препинания, а не часть адреса.
            while end > 0 && matches!(tail[..end].chars().last(), Some('.' | ',' | ';' | ':' | '!' | '?' | ')' | '»')) {
                end -= tail[..end].chars().last().map_or(1, char::len_utf8);
            }
            let url = &tail[..end];
            self.escape(&rest[..start]);
            if url.contains("://") && url.len() > "https://".len() && !(self.in_spoiler && !self.reveal) {
                self.out.push_str("<a href=\"");
                self.escape(url);
                self.out.push_str("\">");
                self.escape(url);
                self.out.push_str("</a>");
            } else {
                self.escape(url);
            }
            rest = &tail[end..];
        }
        self.escape(rest);
    }

    /// Начало блока: отбивка от предыдущего и знаки цитаты.
    fn block(&mut self, gap: bool) {
        if !self.out.is_empty() {
            self.out.push_str(if gap { "<br><br>" } else { "<br>" });
        }
        for _ in 0..self.quotes {
            self.out.push_str("▎ ");
        }
    }

    fn start(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::Paragraph => {
                // В пункте списка абзац продолжает строку с маркером.
                let after_marker = self.out.ends_with("• ") || self.out.ends_with(". ");
                if !(after_marker && !self.lists.is_empty()) {
                    self.block(self.lists.is_empty());
                }
            }
            Tag::Heading { .. } => {
                self.block(true);
                self.out.push_str("<b>");
            }
            Tag::BlockQuote(_) => self.quotes += 1,
            Tag::CodeBlock(kind) => {
                self.block(true);
                self.out.push_str("<code>");
                self.in_code_block = true;
                let _ = matches!(kind, CodeBlockKind::Fenced(_));
            }
            Tag::List(first) => self.lists.push(first),
            Tag::Item => {
                self.block(false);
                for _ in 1..self.lists.len() {
                    self.out.push_str("&nbsp;&nbsp;&nbsp;");
                }
                match self.lists.last_mut() {
                    Some(Some(number)) => {
                        self.out.push_str(&format!("{number}. "));
                        *number += 1;
                    }
                    _ => self.out.push_str("• "),
                }
            }
            Tag::Emphasis => self.out.push_str("<i>"),
            Tag::Strong => self.out.push_str("<b>"),
            Tag::Strikethrough => self.out.push_str("<s>"),
            Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => {
                let safe = safe_link(&dest_url) && !(self.in_spoiler && !self.reveal);
                if safe {
                    self.out.push_str("<a href=\"");
                    self.escape(&dest_url);
                    self.out.push_str("\">");
                }
                self.links.push(safe);
            }
            Tag::Table(_) => self.block(true),
            Tag::TableHead | Tag::TableRow => {
                if !self.out.ends_with("<br>") && !self.out.is_empty() && self.in_table_row_cells > 0 {
                    self.out.push_str("<br>");
                }
                self.in_table_row_cells = 0;
            }
            Tag::TableCell => {
                if self.in_table_row_cells > 0 {
                    self.out.push_str(" | ");
                }
                self.in_table_row_cells += 1;
            }
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Heading(_) => self.out.push_str("</b>"),
            TagEnd::BlockQuote(_) => self.quotes = self.quotes.saturating_sub(1),
            TagEnd::CodeBlock => {
                // Последний перевод строки блока — не пустая строка в конце.
                if self.out.ends_with("<br>") {
                    self.out.truncate(self.out.len() - "<br>".len());
                }
                self.out.push_str("</code>");
                self.in_code_block = false;
            }
            TagEnd::List(_) => {
                self.lists.pop();
            }
            TagEnd::Emphasis => self.out.push_str("</i>"),
            TagEnd::Strong => self.out.push_str("</b>"),
            TagEnd::Strikethrough => self.out.push_str("</s>"),
            TagEnd::Link | TagEnd::Image => {
                if self.links.pop() == Some(true) {
                    self.out.push_str("</a>");
                }
            }
            TagEnd::TableHead | TagEnd::TableRow => self.out.push_str("<br>"),
            TagEnd::Table => {
                if self.out.ends_with("<br>") {
                    self.out.truncate(self.out.len() - "<br>".len());
                }
            }
            _ => {}
        }
    }
}

/// Сообщение для показа в `Text.StyledText`. `reveal` — открыть спойлеры.
pub fn to_html(text: &str, reveal: bool) -> String {
    let marked = mark_spoilers(text);
    let mut html = Html {
        out: String::with_capacity(marked.len() + 16),
        reveal,
        in_spoiler: false,
        lists: Vec::new(),
        quotes: 0,
        in_code_block: false,
        links: Vec::new(),
        in_table_row_cells: 0,
    };
    for event in parser(&marked) {
        match event {
            Event::Start(tag) => html.start(tag),
            Event::End(tag) => html.end(tag),
            Event::Text(text) => html.text(&text),
            Event::Code(code) => {
                html.out.push_str("<code>");
                html.escape(&code);
                html.out.push_str("</code>");
            }
            // HTML из сообщения — это текст, а не разметка.
            Event::Html(raw) | Event::InlineHtml(raw) => html.text(&raw),
            Event::SoftBreak | Event::HardBreak => html.out.push_str("<br>"),
            Event::Rule => {
                html.block(true);
                html.out.push_str("———");
            }
            _ => {}
        }
    }
    html.out
}

/// Разметка в одну строку простого текста — для списка чатов, цитат
/// и уведомлений. Тем же разбором, что и переписка: иначе в строку уезжают
/// обратные кавычки, `[текст](адрес)` и решётки заголовков. Спойлер
/// не раскрывается.
pub fn to_plain(text: &str) -> String {
    let marked = mark_spoilers(text);
    let mut out = String::new();
    let mut in_spoiler = false;
    let mut push = |out: &mut String, piece: &str| {
        for c in piece.chars() {
            match c {
                SPOILER_OPEN => in_spoiler = true,
                SPOILER_CLOSE => in_spoiler = false,
                _ if c.is_whitespace() => {
                    if !out.ends_with(' ') && !out.is_empty() {
                        out.push(' ');
                    }
                }
                _ if in_spoiler => out.push(VEIL),
                _ => out.push(c),
            }
        }
    };
    for event in parser(&marked) {
        match event {
            Event::Text(text) | Event::Code(text) | Event::Html(text) | Event::InlineHtml(text) => {
                push(&mut out, &text)
            }
            Event::SoftBreak | Event::HardBreak => push(&mut out, " "),
            // Граница блока — пробел; конец выделения внутри строки — нет,
            // иначе перед запятой после «**жирно**» вставал бы пробел.
            Event::End(
                TagEnd::Paragraph
                | TagEnd::Heading(_)
                | TagEnd::Item
                | TagEnd::CodeBlock
                | TagEnd::TableCell
                | TagEnd::BlockQuote(_),
            ) => push(&mut out, " "),
            _ => {}
        }
    }
    out.trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_passes_through_escaped() {
        assert_eq!(to_html("a < b & c", false), "a &lt; b &amp; c");
    }

    #[test]
    fn html_from_the_message_is_text() {
        let html = to_html("<img src=\"http://evil/x.png\"> и <b>жирно</b>", false);
        assert!(!html.contains("<img"), "{html}");
        assert!(html.contains("&lt;img"), "{html}");
        assert!(html.contains("&lt;b&gt;"), "{html}");
    }

    #[test]
    fn markdown_image_never_becomes_img() {
        let html = to_html("![кот](https://example.org/cat.png)", false);
        assert!(!html.contains("<img"), "{html}");
        assert_eq!(html, "<a href=\"https://example.org/cat.png\">кот</a>");
    }

    #[test]
    fn emphasis_and_code() {
        assert_eq!(to_html("**ж** *к* ~~з~~ `a<b`", false), "<b>ж</b> <i>к</i> <s>з</s> <code>a&lt;b</code>");
    }

    #[test]
    fn newline_is_a_line_break() {
        assert_eq!(to_html("раз\nдва", false), "раз<br>два");
        assert_eq!(to_html("раз\n\nдва", false), "раз<br><br>два");
    }

    #[test]
    fn bare_urls_become_links_without_trailing_punctuation() {
        assert_eq!(
            to_html("см. https://example.org/a?b=1&c=2.", false),
            "см. <a href=\"https://example.org/a?b=1&amp;c=2\">https://example.org/a?b=1&amp;c=2</a>."
        );
    }

    #[test]
    fn unsafe_link_schemes_stay_text() {
        let html = to_html("[жми](javascript:alert(1)) [файл](file:///etc/passwd)", false);
        assert!(!html.contains("<a "), "{html}");
        assert!(html.contains("жми") && html.contains("файл"), "{html}");
    }

    #[test]
    fn quote_in_link_cannot_break_out_of_the_attribute() {
        let html = to_html("[x](https://e.org/\"><img>)", false);
        assert!(!html.contains("<img"), "{html}");
    }

    #[test]
    fn spoiler_is_veiled_until_revealed() {
        assert_eq!(to_html("тайна: ||да нет||", false), "тайна: ▒▒ ▒▒▒");
        assert_eq!(to_html("тайна: ||да нет||", true), "тайна: да нет");
        assert!(has_spoiler("a ||b|| c"));
        assert!(!has_spoiler("a || b"));
    }

    #[test]
    fn spoiler_hides_a_link_address() {
        let html = to_html("||https://example.org/secret||", false);
        assert!(!html.contains("example"), "{html}");
    }

    #[test]
    fn lists_and_quotes() {
        assert_eq!(to_html("- раз\n- два", false), "• раз<br>• два");
        assert_eq!(to_html("1. раз\n2. два", false), "1. раз<br>2. два");
        assert_eq!(to_html("> цитата", false), "▎ цитата");
    }

    #[test]
    fn code_block_keeps_lines_and_indent() {
        assert_eq!(to_html("```\nfn a() {\n  b\n}\n```", false), "<code>fn&nbsp;a()&nbsp;{<br>&nbsp;&nbsp;b<br>}</code>");
    }

    #[test]
    fn plain_strips_markup() {
        assert_eq!(to_plain("# Заголовок\n**жирно** и `код` [ссылка](https://e.org)"), "Заголовок жирно и код ссылка");
        assert_eq!(to_plain("секрет ||вот он||"), "секрет ▒▒▒ ▒▒");
        assert_eq!(to_plain("**жирно**, *курсив*, `код`."), "жирно, курсив, код.");
    }
}
