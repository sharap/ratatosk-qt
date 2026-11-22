//! Голосовые и видеосообщения: разбор имён и запись голоса.
//!
//! Запись едет обычным вложением, а её вид и длительность зашиты в имя:
//! `12345.voice.ogg`, `12345.video.mp4`, где число — длительность в
//! миллисекундах. Поля у ядра для этого нет. Имя путешествует вместе
//! с предложением файла и подписано, как всё остальное: выбирает его
//! отправитель — та же степень доверия, что и к самим байтам.
//!
//! Вид говорит, **как показать**, а не «можно ли доверять байтам»: перед
//! проигрыванием формат проверяется по сигнатуре.
//!
//! Пишет `ffmpeg`, как и в приложении на Compose: он берёт звук с микрофона,
//! кодирует в Opus и вторым проходом декодирует готовый файл — оттуда
//! точная длительность и честные столбики громкости.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        // Есть ли чем писать: найден ли `ffmpeg`.
        #[qproperty(bool, available)]
        #[qproperty(bool, recording)]
        type Voice = super::VoiceRust;

        /// Запись готова: файл, длительность и столбики громкости
        /// (числа от 0 до 1 через запятую).
        #[qsignal]
        fn recorded(self: Pin<&mut Voice>, path: QString, duration_ms: f64, peaks: QString);

        /// Записать не вышло: текст для показа.
        #[qsignal]
        fn failed(self: Pin<&mut Voice>, reason: QString);

        /// Видеосообщение готово: файл, длительность и обложка (путь
        /// к картинке; пусто — обложки нет).
        #[qsignal]
        #[cxx_name = "videoReady"]
        fn video_ready(self: Pin<&mut Voice>, path: QString, duration_ms: f64, cover: QString);

        /// Куда окну писать черновик видеосообщения.
        #[qinvokable]
        #[cxx_name = "videoDraft"]
        fn video_draft(self: &Voice) -> QString;

        /// Готовит записанный черновик к отправке: квадрат, размер, имя
        /// с длительностью, обложка. Итог — `videoReady` или `failed`.
        #[qinvokable]
        #[cxx_name = "finishVideo"]
        fn finish_video(self: Pin<&mut Voice>, draft: &QString);

        /// Стирает черновик: человек передумал.
        #[qinvokable]
        #[cxx_name = "dropVideo"]
        fn drop_video(self: &Voice, draft: &QString);

        /// Начинает запись. Пустая строка — пошла, иначе текст отказа.
        #[qinvokable]
        fn start(self: Pin<&mut Voice>) -> QString;

        /// Останавливает запись и готовит её к отправке; итог — `recorded`
        /// или `failed`.
        #[qinvokable]
        fn stop(self: Pin<&mut Voice>);

        /// Бросает запись и стирает файл: человек передумал.
        #[qinvokable]
        fn cancel(self: Pin<&mut Voice>);

        /// Вид записи по имени: voice, video или пусто — обычное вложение.
        #[qinvokable]
        #[cxx_name = "kindOf"]
        fn kind_of(self: &Voice, name: &QString) -> QString;

        /// Длительность записи по имени, мс; 0 — это не запись.
        #[qinvokable]
        #[cxx_name = "durationOf"]
        fn duration_of(self: &Voice, name: &QString) -> f64;

        /// Тот ли формат внутри файла, что обещает вид: проверяется
        /// сигнатура, а не имя.
        #[qinvokable]
        #[cxx_name = "looksLike"]
        fn looks_like(self: &Voice, path: &QString, kind: &QString) -> bool;
    }

    impl cxx_qt::Threading for Voice {}
}

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;

use crate::account;

const TOOL: &str = "ffmpeg";
const RATE: u32 = 48_000;
const BARS: usize = 48;

/// Час записи — потолок: дальше это не голосовое сообщение.
const MAX_VOICE_MS: u64 = 60 * 60 * 1000;
/// Пять минут — потолок: дальше это не сообщение, а фильм.
const MAX_VIDEO_MS: u64 = 5 * 60 * 1000;
/// Короче — не запись, а случайное нажатие.
const MIN_VOICE_MS: u64 = 500;
/// Тише этого (доля полной шкалы) — не речь, а молчащий микрофон.
const SILENCE: f32 = 0.002;
/// Выравнивание громкости при записи. Встроенные микрофоны пишут тихо,
/// и без него голосовое едва слышно. Срез низов убирает гул, а усиление
/// ограничено тридцатью разами: тишину до шума оно не раздует.
const LEVELLING: &str = "highpass=f=80,dynaudnorm=f=200:g=15:p=0.9:m=30";

/// Выключен ли микрофон в системе. `None` — спросить не у кого
/// (нет `pactl`): тогда о тишине скажет сама запись.
fn microphone_muted() -> Option<bool> {
    let output = Command::new("pactl")
        .args(["get-source-mute", "@DEFAULT_SOURCE@"])
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let answer = String::from_utf8_lossy(&output.stdout).to_lowercase();
    Some(answer.contains("yes"))
}

/// Длительность по имени вида `<число><suffix>`; `None` — имя не наше.
///
/// Число проверяется, а не принимается на веру: пустое, нечисловое или
/// несусветное означает обычное вложение, а не полосу длиной в годы.
fn duration_in_name(name: &str, suffix: &str, max_ms: u64) -> Option<u64> {
    let digits = name.trim().strip_suffix(suffix)?;
    if digits.is_empty() || digits.len() > 9 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok().filter(|ms| (1..=max_ms).contains(ms))
}

pub fn voice_duration(name: &str) -> Option<u64> {
    duration_in_name(name, ".voice.ogg", MAX_VOICE_MS)
}

pub fn video_duration(name: &str) -> Option<u64> {
    duration_in_name(name, ".video.mp4", MAX_VIDEO_MS)
}

fn voice_name(duration_ms: u64) -> String {
    format!("{}.voice.ogg", duration_ms.min(MAX_VOICE_MS))
}

fn head(path: &Path, len: usize) -> Option<Vec<u8>> {
    let mut bytes = vec![0; len];
    std::fs::File::open(path).ok()?.read_exact(&mut bytes).ok()?;
    Some(bytes)
}

/// Ogg начинается с `OggS`.
fn looks_like_ogg(path: &Path) -> bool {
    head(path, 4).is_some_and(|head| head == b"OggS")
}

/// MP4 узнаётся по `ftyp` во втором слове.
fn looks_like_mp4(path: &Path) -> bool {
    head(path, 12).is_some_and(|head| &head[4..8] == b"ftyp")
}

/// Столбики громкости по сырому звуку: пик на каждую сотую секунды копится
/// по ходу чтения, а в конце сводится к [`BARS`] столбикам.
#[derive(Default)]
struct Loudness {
    frames: u64,
    slices: Vec<u16>,
    in_slice: u32,
    peak: u16,
    /// Младший байт отсчёта, оставшийся от прошлого куска.
    carry: Option<u8>,
}

impl Loudness {
    const SLICE: u32 = RATE / 100;

    fn feed(&mut self, mut bytes: &[u8]) {
        if let Some(low) = self.carry.take() {
            if let Some((high, rest)) = bytes.split_first() {
                self.sample(i16::from_le_bytes([low, *high]));
                bytes = rest;
            } else {
                self.carry = Some(low);
            }
        }
        let mut pairs = bytes.chunks_exact(2);
        for pair in &mut pairs {
            self.sample(i16::from_le_bytes([pair[0], pair[1]]));
        }
        if let [low] = pairs.remainder() {
            self.carry = Some(*low);
        }
    }

    fn sample(&mut self, value: i16) {
        self.frames += 1;
        self.peak = self.peak.max(value.unsigned_abs());
        self.in_slice += 1;
        if self.in_slice == Self::SLICE {
            self.slices.push(self.peak);
            self.peak = 0;
            self.in_slice = 0;
        }
    }

    fn duration_ms(&self) -> u64 {
        self.frames * 1000 / u64::from(RATE)
    }

    /// Каждому столбику — своя доля записи; у короткой они повторяются,
    /// и это честнее, чем рисовать пустоту.
    fn bars(mut self) -> Vec<f32> {
        if self.in_slice > 0 {
            self.slices.push(self.peak);
        }
        if self.slices.is_empty() {
            return Vec::new();
        }
        (0..BARS)
            .map(|bar| {
                let from = (bar * self.slices.len() / BARS).min(self.slices.len() - 1);
                let to = ((bar + 1) * self.slices.len() / BARS).clamp(from + 1, self.slices.len());
                let peak = self.slices[from..to].iter().copied().max().unwrap_or(0);
                f32::from(peak) / 32768.0
            })
            .collect()
    }
}

/// Считает длительность и столбики громкости по готовому файлу.
fn measure(file: &Path) -> Option<(u64, Vec<f32>)> {
    let mut decoder = Command::new(TOOL)
        .args(["-hide_banner", "-loglevel", "error", "-i"])
        .arg(file)
        .args(["-f", "s16le", "-acodec", "pcm_s16le", "-ar", &RATE.to_string(), "-ac", "1", "-"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut loudness = Loudness::default();
    let mut pcm = decoder.stdout.take()?;
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        match pcm.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(read) => loudness.feed(&buffer[..read]),
        }
    }
    let _ = decoder.wait();
    (loudness.frames > 0).then(|| (loudness.duration_ms(), loudness.bars()))
}

fn tool_exists() -> bool {
    Command::new(TOOL)
        .arg("-version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn recordings_dir() -> PathBuf {
    account::root().join("cache").join("voice")
}

/// Ждёт завершения не дольше срока; `true` — дождались.
fn wait_for(child: &mut Child, limit: Duration) -> bool {
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) | Err(_) => return true,
            Ok(None) if started.elapsed() >= limit => return false,
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
}

pub struct VoiceRust {
    available: bool,
    recording: bool,
    process: Option<Child>,
    target: Option<PathBuf>,
}

impl Default for VoiceRust {
    fn default() -> Self {
        Self { available: tool_exists(), recording: false, process: None, target: None }
    }
}

impl qobject::Voice {
    /// Пробует `pulse`, затем `alsa`: первое есть почти всегда, второе —
    /// когда звуковой сервер не поднят.
    pub fn start(mut self: Pin<&mut Self>) -> QString {
        if self.process.is_some() {
            return QString::default();
        }
        if !self.available {
            return QString::from("Записывать нечем: не найден ffmpeg");
        }
        // Выключенный микрофон пишет тишину: сказать об этом до записи
        // честнее, чем отправить собеседнику пустое голосовое.
        if microphone_muted() == Some(true) {
            return QString::from("Микрофон выключен в системе — включите его в настройках звука");
        }
        let dir = recordings_dir();
        if let Err(error) = std::fs::create_dir_all(&dir) {
            return QString::from(&format!("{}: {error}", dir.display()));
        }
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_millis());
        let file = dir.join(format!("recording-{stamp}.ogg"));
        // С выравниванием громкости, а если в этой сборке ffmpeg нет такого
        // фильтра — без него: тихая запись лучше никакой.
        let attempts = [("pulse", true), ("alsa", true), ("pulse", false), ("alsa", false)];
        for (device, levelled) in attempts {
            let mut command = Command::new(TOOL);
            command.args(["-hide_banner", "-loglevel", "error", "-f", device, "-i", "default"]);
            if levelled {
                command.args(["-af", LEVELLING]);
            }
            let started = command
                .args(["-ac", "1", "-ar", &RATE.to_string(), "-c:a", "libopus", "-b:a", "24k", "-y"])
                .arg(&file)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
            let Ok(mut child) = started else { continue };
            // Если микрофона нет, ffmpeg умирает сразу — тогда пробуем
            // следующий способ, а не показываем идущую впустую запись.
            if wait_for(&mut child, Duration::from_millis(400)) {
                continue;
            }
            self.as_mut().rust_mut().process = Some(child);
            self.as_mut().rust_mut().target = Some(file);
            self.as_mut().set_recording(true);
            return QString::default();
        }
        let _ = std::fs::remove_file(&file);
        QString::from("Микрофон не найден")
    }

    pub fn stop(mut self: Pin<&mut Self>) {
        let process = self.as_mut().rust_mut().process.take();
        let target = self.as_mut().rust_mut().target.take();
        self.as_mut().set_recording(false);
        let (Some(mut process), Some(file)) = (process, target) else { return };
        let qt_thread = self.qt_thread();
        // Ожидание ffmpeg и второй проход — не на потоке окна.
        std::thread::spawn(move || {
            // «q» в стандартный ввод — просьба закончить по-хорошему: иначе
            // Ogg останется недописанным, и получится файл без конца.
            if let Some(mut stdin) = process.stdin.take() {
                let _ = stdin.write_all(b"q\n");
                let _ = stdin.flush();
            }
            if !wait_for(&mut process, Duration::from_secs(3)) {
                let _ = process.kill();
                let _ = process.wait();
            }
            // Пустое отправлять нельзя: собеседник увидит полосу, за которой
            // ничего нет.
            let measured = looks_like_ogg(&file).then(|| measure(&file)).flatten();
            let done = match measured {
                Some((_, peaks)) if peaks.iter().all(|peak| *peak < SILENCE) => {
                    Err("Микрофон молчит: в записи тишина. Проверьте, что он включён и выбран в настройках звука".to_owned())
                }
                Some((duration_ms, peaks)) if duration_ms >= MIN_VOICE_MS => {
                    let named = file.with_file_name(voice_name(duration_ms));
                    std::fs::rename(&file, &named).map(|()| (named, duration_ms, peaks)).map_err(|e| e.to_string())
                }
                Some(_) => Err("Запись слишком короткая".to_owned()),
                None => Err("Записать не удалось".to_owned()),
            };
            if done.is_err() {
                let _ = std::fs::remove_file(&file);
            }
            let _ = qt_thread.queue(move |voice| match done {
                Ok((path, duration_ms, peaks)) => {
                    let peaks = peaks.iter().map(|peak| format!("{peak:.3}")).collect::<Vec<_>>().join(",");
                    voice.recorded(
                        QString::from(&*path.to_string_lossy()),
                        duration_ms as f64,
                        QString::from(&peaks),
                    );
                }
                Err(reason) => voice.failed(QString::from(&reason)),
            });
        });
    }

    pub fn video_draft(&self) -> QString {
        let dir = recordings_dir();
        let _ = std::fs::create_dir_all(&dir);
        crate::files::restrict_to_owner(&dir);
        QString::from(&*dir.join(VIDEO_DRAFT).to_string_lossy())
    }

    pub fn drop_video(&self, draft: &QString) {
        // Стираем только свой черновик: путь приходит из окна.
        let path = PathBuf::from(draft.to_string().trim_start_matches("file://"));
        if path.parent() == Some(recordings_dir().as_path()) {
            let _ = std::fs::remove_file(path);
        }
    }

    pub fn finish_video(self: Pin<&mut Self>, draft: &QString) {
        let draft = PathBuf::from(draft.to_string().trim_start_matches("file://"));
        let qt_thread = self.qt_thread();
        // Перекодирование — секунды: не на потоке окна.
        std::thread::spawn(move || {
            let done = prepare_video(&draft);
            let _ = std::fs::remove_file(&draft);
            let _ = qt_thread.queue(move |voice| match done {
                Ok((file, duration_ms, cover)) => voice.video_ready(
                    QString::from(&*file.to_string_lossy()),
                    duration_ms as f64,
                    QString::from(&*cover.map(|cover| cover.to_string_lossy().into_owned()).unwrap_or_default()),
                ),
                Err(reason) => voice.failed(QString::from(&reason)),
            });
        });
    }

    pub fn cancel(mut self: Pin<&mut Self>) {
        if let Some(mut process) = self.as_mut().rust_mut().process.take() {
            let _ = process.kill();
            let _ = process.wait();
        }
        if let Some(file) = self.as_mut().rust_mut().target.take() {
            let _ = std::fs::remove_file(file);
        }
        self.set_recording(false);
    }

    pub fn kind_of(&self, name: &QString) -> QString {
        let name = name.to_string();
        QString::from(if voice_duration(&name).is_some() {
            "voice"
        } else if video_duration(&name).is_some() {
            "video"
        } else {
            ""
        })
    }

    pub fn duration_of(&self, name: &QString) -> f64 {
        let name = name.to_string();
        voice_duration(&name).or_else(|| video_duration(&name)).unwrap_or(0) as f64
    }

    pub fn looks_like(&self, path: &QString, kind: &QString) -> bool {
        let path = path.to_string();
        let path = Path::new(path.strip_prefix("file://").unwrap_or(&path));
        match kind.to_string().as_str() {
            "voice" => looks_like_ogg(path),
            "video" => looks_like_mp4(path),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_comes_from_a_well_formed_name_only() {
        assert_eq!(voice_duration("12345.voice.ogg"), Some(12345));
        assert_eq!(voice_duration(" 1.voice.ogg "), Some(1));
        assert_eq!(voice_duration("0.voice.ogg"), None);
        assert_eq!(voice_duration(".voice.ogg"), None);
        assert_eq!(voice_duration("12a.voice.ogg"), None);
        assert_eq!(voice_duration("-5.voice.ogg"), None);
        assert_eq!(voice_duration("song.ogg"), None);
        // Час — потолок.
        assert_eq!(voice_duration("3600000.voice.ogg"), Some(3_600_000));
        assert_eq!(voice_duration("3600001.voice.ogg"), None);
        assert_eq!(voice_duration("9999999999.voice.ogg"), None);

        assert_eq!(video_duration("7000.video.mp4"), Some(7000));
        assert_eq!(video_duration("300001.video.mp4"), None);
        assert_eq!(video_duration("7000.voice.ogg"), None);
        assert_eq!(voice_name(99_999_999), "3600000.voice.ogg");
    }

    #[test]
    fn loudness_counts_frames_and_peaks_across_chunk_borders() {
        // Секунда: первая половина тихая, вторая громкая.
        let mut pcm = Vec::new();
        for at in 0..RATE {
            let value: i16 = if at < RATE / 2 { 100 } else { -16384 };
            pcm.extend_from_slice(&value.to_le_bytes());
        }
        let mut whole = Loudness::default();
        whole.feed(&pcm);
        // Тот же звук нечётными кусками: отсчёт рвётся между байтами.
        let mut torn = Loudness::default();
        for chunk in pcm.chunks(4097) {
            torn.feed(chunk);
        }
        assert_eq!(whole.duration_ms(), 1000);
        assert_eq!(torn.duration_ms(), 1000);
        let (whole, torn) = (whole.bars(), torn.bars());
        assert_eq!(whole, torn);
        assert_eq!(whole.len(), BARS);
        assert!(whole[0] < 0.01);
        assert!((whole[BARS - 1] - 0.5).abs() < 0.001);
    }

    #[test]
    fn short_sound_still_fills_every_bar() {
        let mut loudness = Loudness::default();
        loudness.feed(&[0, 64].repeat(1000));
        let bars = loudness.bars();
        assert_eq!(bars.len(), BARS);
        assert!(bars.iter().all(|bar| (*bar - 0.5).abs() < 0.001));
        assert!(Loudness::default().bars().is_empty());
    }

    #[test]
    fn format_is_checked_by_signature() {
        let dir = std::env::temp_dir().join(format!("ratatosk-qt-voice-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ogg = dir.join("a.voice.ogg");
        std::fs::write(&ogg, b"OggS\0\0\0\0").unwrap();
        let fake = dir.join("b.voice.ogg");
        std::fs::write(&fake, b"#!/bin/sh\n").unwrap();
        let mp4 = dir.join("c.video.mp4");
        std::fs::write(&mp4, b"\0\0\0\x18ftypmp42....").unwrap();
        assert!(looks_like_ogg(&ogg));
        assert!(!looks_like_ogg(&fake));
        assert!(looks_like_mp4(&mp4));
        assert!(!looks_like_mp4(&ogg));
        assert!(!looks_like_mp4(&dir.join("нет такого")));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

// --- Видеосообщение ---------------------------------------------------------------

/// Имя черновика: пишет его окно (камера у Qt), готовит — `prepare_video`.
const VIDEO_DRAFT: &str = "video-draft.mp4";

/// Сторона кружочка в точках. Кратна 64 нарочно: видео другой ширины
/// слабое видеоядро (OpenGL ES 2) показывает полосами, и такому получателю
/// пришлось бы перекодировать его перед показом (см. `files::fit_video`).
const VIDEO_SIDE: u32 = 384;

/// Длительность ролика, мс, — как её называет `ffprobe`.
fn probe_duration_ms(path: &Path) -> Option<u64> {
    let probe = Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0"])
        .arg(path)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let seconds: f64 = String::from_utf8_lossy(&probe.stdout).trim().parse().ok()?;
    (seconds.is_finite() && seconds > 0.0).then(|| (seconds * 1000.0).round() as u64)
}

/// Чем в этой системе кодируется H.264.
///
/// `libx264` есть не везде: в Fedora ffmpeg собран без него, и кодировщик
/// там — `libopenh264`. Спрашиваем сам ffmpeg, один раз.
pub fn h264_encoder() -> Option<&'static str> {
    static FOUND: std::sync::OnceLock<Option<&'static str>> = std::sync::OnceLock::new();
    *FOUND.get_or_init(|| {
        let listed = Command::new(TOOL)
            .args(["-hide_banner", "-encoders"])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        pick_h264(&String::from_utf8_lossy(&listed.stdout))
    })
}

/// Выбор из перечня кодировщиков ffmpeg: программный, а не аппаратный, —
/// аппаратные названы в перечне и там, где их железа нет.
fn pick_h264(encoders: &str) -> Option<&'static str> {
    ["libx264", "libopenh264"]
        .into_iter()
        .find(|name| encoders.lines().any(|line| line.split_whitespace().nth(1) == Some(name)))
}

/// Аргументы кодирования H.264 выбранным кодировщиком. У `libopenh264`
/// нет ни пресетов, ни постоянного качества — ему называют битрейт.
pub fn h264_args(encoder: &str, bitrate_kbps: u32) -> Vec<String> {
    let mut args = vec!["-c:v".to_owned(), encoder.to_owned()];
    if encoder == "libx264" {
        args.extend(["-preset", "veryfast", "-crf", "27"].map(str::to_owned));
    } else {
        args.extend(["-b:v".to_owned(), format!("{bitrate_kbps}k")]);
    }
    args
}

/// Аргументы перекодирования черновика в кружочек: квадрат из середины
/// кадра, `VIDEO_SIDE` точек, H.264 и AAC — то, что играет и Android.
fn video_args(side: u32, encoder: &str) -> Vec<String> {
    let mut args =
        vec!["-vf".to_owned(), format!("crop='min(iw,ih)':'min(iw,ih)',scale={side}:{side},format=yuv420p")];
    args.extend(h264_args(encoder, 700));
    // Оглавление в начале файла: получатель начнёт играть, не дочитав.
    args.extend(["-c:a", "aac", "-b:a", "64k", "-ac", "1", "-movflags", "+faststart"].map(str::to_owned));
    args
}

/// Черновик → видеосообщение: файл с длительностью в имени и обложка.
fn prepare_video(draft: &Path) -> Result<(PathBuf, u64, Option<PathBuf>), String> {
    if !looks_like_mp4(draft) {
        return Err("Запись не получилась: камера не отдала видео".to_owned());
    }
    let Some(encoder) = h264_encoder() else {
        return Err("Видео не подготовилось: в ffmpeg этой системы нет кодировщика H.264".to_owned());
    };
    let dir = recordings_dir();
    let staged = dir.join("video-staged.mp4");
    let encoded = Command::new(TOOL)
        .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
        .arg(draft)
        .args(video_args(VIDEO_SIDE, encoder))
        .arg(&staged)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|error| format!("Видео не подготовилось: не запустился ffmpeg ({error})"))?;
    if !encoded.status.success() {
        let _ = std::fs::remove_file(&staged);
        let why = String::from_utf8_lossy(&encoded.stderr);
        let why = why.lines().last().unwrap_or_default();
        return Err(format!("Видео не подготовилось: {why}"));
    }
    // Длительность — у готового файла: она уходит в имя, и по ней ролик
    // показывается до приёма.
    let Some(duration_ms) = probe_duration_ms(&staged).filter(|ms| *ms >= 300) else {
        let _ = std::fs::remove_file(&staged);
        return Err("Запись слишком короткая".to_owned());
    };
    let duration_ms = duration_ms.min(MAX_VIDEO_MS);
    let file = dir.join(format!("{duration_ms}.video.mp4"));
    std::fs::rename(&staged, &file).map_err(|error| format!("Видео не сохранилось: {error}"))?;
    Ok((file.clone(), duration_ms, video_cover(&file, &dir)))
}

/// Обложка — кадр из начала ролика, не тяжелее предела превью у ядра.
/// Не вышла — ролик уйдёт без неё: это не повод не отправлять.
fn video_cover(file: &Path, dir: &Path) -> Option<PathBuf> {
    let cover = dir.join("video-cover.jpg");
    let limit = ratatosk_ffi::max_preview_bytes() as u64;
    for (side, quality) in [(240, "5"), (160, "8"), (96, "12")] {
        let made = Command::new(TOOL)
            .args(["-hide_banner", "-loglevel", "error", "-y", "-ss", "0.2", "-i"])
            .arg(file)
            .args(["-frames:v", "1", "-vf", &format!("scale={side}:{side}"), "-q:v", quality])
            .arg(&cover)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
        if made && std::fs::metadata(&cover).is_ok_and(|meta| meta.len() > 0 && meta.len() <= limit) {
            return Some(cover);
        }
    }
    let _ = std::fs::remove_file(&cover);
    None
}

#[cfg(test)]
mod video_tests {
    use super::*;

    #[test]
    fn the_side_plays_on_a_weak_gpu_without_refitting() {
        assert_eq!(VIDEO_SIDE % 64, 0);
        let args = video_args(VIDEO_SIDE, "libx264").join(" ");
        assert!(args.contains("scale=384:384"), "{args}");
        assert!(args.contains("crop='min(iw,ih)':'min(iw,ih)'"), "{args}");
        assert!(args.contains("-c:v libx264 -preset veryfast -crf 27"), "{args}");
        // Другому кодировщику называют битрейт: постоянного качества у него нет.
        let args = video_args(VIDEO_SIDE, "libopenh264").join(" ");
        assert!(args.contains("-c:v libopenh264 -b:v 700k"), "{args}");
        assert!(!args.contains("crf") && !args.contains("preset"), "{args}");
    }

    #[test]
    fn the_encoder_is_the_software_one_the_system_has() {
        // Перечень Fedora: libx264 нет, аппаратные названы, хотя железа нет.
        let fedora = " V....D libopenh264          OpenH264 H.264\n V....D h264_nvenc           NVIDIA NVENC\n A....D aac                  AAC\n";
        assert_eq!(pick_h264(fedora), Some("libopenh264"));
        let both = " V....D libx264              libx264 H.264\n V....D libopenh264          OpenH264\n";
        assert_eq!(pick_h264(both), Some("libx264"));
        assert_eq!(pick_h264(" V....D h264_vaapi           H.264/AVC (VAAPI)\n"), None);
        // Имя в описании другого кодировщика — не кодировщик.
        assert_eq!(pick_h264(" V....D other                wraps libx264 somehow\n"), None);
    }

    /// Настоящий проход, если в системе есть ffmpeg: прямоугольный ролик
    /// со звуком становится квадратным кружочком с длительностью в имени.
    #[test]
    fn a_draft_becomes_a_square_named_message() {
        // Нет ffmpeg или кодировщика — проверять нечем.
        if h264_encoder().is_none() {
            return;
        }
        let root = std::env::temp_dir().join(format!("ratatosk-video-test-{}", std::process::id()));
        std::env::set_var("RATATOSK_QT_ROOT", &root);
        let dir = recordings_dir();
        std::fs::create_dir_all(&dir).unwrap();
        let draft = dir.join(VIDEO_DRAFT);
        let made = Command::new(TOOL)
            .args(["-v", "error", "-y", "-f", "lavfi", "-i", "testsrc=size=640x480:rate=30", "-f", "lavfi", "-i", "sine"])
            .args(["-t", "2", "-pix_fmt", "yuv420p"])
            .arg(&draft)
            .status()
            .unwrap();
        assert!(made.success());

        let (file, duration_ms, cover) = prepare_video(&draft).expect("подготовка");
        assert!((1800..=2300).contains(&duration_ms), "{duration_ms}");
        let name = file.file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!(video_duration(&name), Some(duration_ms), "{name}");
        assert!(looks_like_mp4(&file));
        let size = Command::new("ffprobe")
            .args(["-v", "error", "-select_streams", "v:0", "-show_entries", "stream=width,height", "-of", "csv=p=0"])
            .arg(&file)
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&size.stdout).trim().trim_end_matches(','), "384,384");
        let cover = cover.expect("обложка");
        assert!(std::fs::metadata(&cover).unwrap().len() <= ratatosk_ffi::max_preview_bytes() as u64);

        // Не видео — отказ словами, а не ролик из мусора.
        std::fs::write(&draft, b"not a video at all").unwrap();
        assert!(prepare_video(&draft).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
