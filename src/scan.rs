//! Чтение QR-кода с кадра камеры или с картинки (снимок, скриншот).
//!
//! Камеру держит окно (Qt Multimedia), сюда приходит готовый кадр;
//! картинку человек выбирает сам. Распознаёт `rqrr` — на этом же
//! устройстве: ни кадр, ни картинка никуда не уходят и не сохраняются.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qimage.h");
        type QImage = cxx_qt_lib::QImage;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        type Scanner = super::ScannerRust;

        /// Текст первого QR-кода на кадре; пусто — кода не видно.
        #[qinvokable]
        fn decode(self: &Scanner, frame: &QImage) -> QString;

        /// То же для картинки из файла (путь или `file://`). Пусто — кода
        /// не нашлось либо файл не картинка: причину говорит `fileTrouble`.
        #[qinvokable]
        #[cxx_name = "decodeFile"]
        fn decode_file(self: &Scanner, path: &QString) -> QString;

        /// Почему последняя картинка не прочиталась — словами для человека.
        #[qinvokable]
        #[cxx_name = "fileTrouble"]
        fn file_trouble(self: &Scanner, path: &QString) -> QString;
    }
}

use cxx_qt_lib::{QImage, QString, TransformationMode};

#[derive(Default)]
pub struct ScannerRust;

/// Больше этого кадр не разбираем: окно присылает его уже уменьшенным,
/// а предел — на случай, если пришлёт не тот.
const MAX_SIDE: i32 = 1024;

/// Длиннее этого текст из кода не берём. Самое длинное, что мы сами кладём
/// в код, — карточка контакта со всеми адресами, и она заметно короче.
const MAX_TEXT: usize = 4096;

/// Картинку тяжелее не читаем: снимок камеры телефона в это укладывается.
const MAX_FILE_BYTES: u64 = 40 * 1024 * 1024;

/// До каких размеров уменьшаем картинку перед разбором, по очереди.
/// Код на снимке бывает и во весь кадр, и в углу: мелкому нужна картинка
/// покрупнее, а крупный на большой картинке распознаётся хуже и дольше.
const FILE_SIDES: [i32; 3] = [1024, 640, 400];

impl qobject::Scanner {
    pub fn decode(&self, frame: &QImage) -> QString {
        QString::from(&read_image(frame).unwrap_or_default())
    }

    pub fn decode_file(&self, path: &QString) -> QString {
        QString::from(&read_file(&path.to_string()).unwrap_or_default())
    }

    pub fn file_trouble(&self, path: &QString) -> QString {
        QString::from(read_file(&path.to_string()).err().unwrap_or_default())
    }
}

/// Код с кадра или картинки; `None` — кода не видно.
fn read_image(image: &QImage) -> Option<String> {
    let (width, height) = (image.width(), image.height());
    if image.is_null() || width < 21 || height < 21 || width > MAX_SIDE || height > MAX_SIDE {
        return None;
    }
    // Яркость точки — по одной на вызов: картинка маленькая, а доступа
    // к её памяти привязка не даёт.
    let (width, height) = (width as usize, height as usize);
    let mut luma = vec![0u8; width * height];
    for y in 0..height {
        for x in 0..width {
            luma[y * width + x] = image.pixel_color(x as i32, y as i32).lightness().clamp(0, 255) as u8;
        }
    }
    read_code(&luma, width, height)
}

/// Код с картинки из файла, либо слова о том, почему его нет.
fn read_file(path: &str) -> Result<String, &'static str> {
    let path = std::path::PathBuf::from(crate::files::local_path(path));
    let size = std::fs::metadata(&path).map_err(|_| "Файл не прочитался")?.len();
    if size > MAX_FILE_BYTES {
        return Err("Картинка слишком большая");
    }
    let bytes = std::fs::read(&path).map_err(|_| "Файл не прочитался")?;
    let image = QImage::from_data(&bytes, None).filter(|image| !image.is_null()).ok_or("Это не картинка")?;
    let longest = image.width().max(image.height());
    for side in FILE_SIDES {
        // Больше, чем есть, не растягиваем: мелкую картинку читаем как есть.
        let found = if longest <= side {
            read_image(&image)
        } else if image.width() >= image.height() {
            read_image(&image.scaled_to_width(side, TransformationMode::SmoothTransformation))
        } else {
            read_image(&image.scaled_to_height(side, TransformationMode::SmoothTransformation))
        };
        if let Some(text) = found {
            return Ok(text);
        }
        if longest <= side {
            break;
        }
    }
    Err("QR-код на картинке не найден")
}

/// Первый читаемый код на картинке в градациях серого.
///
/// Сначала как есть — тёмный код на светлом. Не нашёлся — с перевёрнутой
/// яркостью: в тёмной теме код нередко рисуют светлым по тёмному, а
/// разборщик таких сам не берёт.
pub fn read_code(luma: &[u8], width: usize, height: usize) -> Option<String> {
    if luma.len() != width * height {
        return None;
    }
    read_dark_on_light(width, height, |x, y| luma[y * width + x])
        .or_else(|| read_dark_on_light(width, height, |x, y| 255 - luma[y * width + x]))
}

fn read_dark_on_light(width: usize, height: usize, at: impl FnMut(usize, usize) -> u8) -> Option<String> {
    let mut prepared = rqrr::PreparedImage::prepare_from_greyscale(width, height, at);
    prepared
        .detect_grids()
        .into_iter()
        .find_map(|grid| grid.decode().ok().map(|(_, text)| text))
        .filter(|text| !text.is_empty() && text.len() <= MAX_TEXT)
}

#[cfg(test)]
mod tests {
    use super::read_code;

    /// Рисует код так, как его показывает окно: клетки с полем вокруг.
    fn picture(text: &str, cell: usize) -> (Vec<u8>, usize) {
        drawn(text, cell, 4, 0, 255, 255)
    }

    /// Код с полем `quiet` клеток цвета `light` на фоне `around`.
    fn drawn(text: &str, cell: usize, quiet: usize, dark: u8, light: u8, around: u8) -> (Vec<u8>, usize) {
        let code = qrcode::QrCode::new(text.as_bytes()).expect("код");
        let modules = code.width();
        let colors = code.to_colors();
        let edge = 6;
        let side = (modules + 2 * edge) * cell;
        let mut luma = vec![around; side * side];
        for row in 0..modules + 2 * quiet {
            for column in 0..modules + 2 * quiet {
                let inside = row >= quiet && column >= quiet && row < modules + quiet && column < modules + quiet;
                let is_dark = inside && colors[(row - quiet) * modules + column - quiet] == qrcode::Color::Dark;
                for y in 0..cell {
                    for x in 0..cell {
                        luma[((row + edge - quiet) * cell + y) * side + (column + edge - quiet) * cell + x] =
                            if is_dark { dark } else { light };
                    }
                }
            }
        }
        (luma, side)
    }

    const CARD: &str = "ratatosk:contact?ik=8HDG761GBCM885CSV7XNGRDS&lan=192.168.1.20:40123&name=%D0%90%D0%BB%D0%B8%D1%81%D0%B0";

    #[test]
    fn reads_a_light_code_on_a_dark_ground() {
        // Тёмная тема: светлые клетки по тёмному, поле тоже тёмное.
        let (luma, side) = drawn(CARD, 4, 4, 235, 20, 20);
        assert_eq!(read_code(&luma, side, side).as_deref(), Some(CARD));
    }

    #[test]
    fn reads_a_code_whose_ground_is_not_white() {
        // Серое и цветное поле: хватает разницы в яркости.
        let (luma, side) = drawn(CARD, 4, 4, 30, 150, 150);
        assert_eq!(read_code(&luma, side, side).as_deref(), Some(CARD));
        // Белая карточка с кодом на тёмной странице.
        let (luma, side) = drawn(CARD, 4, 4, 0, 255, 25);
        assert_eq!(read_code(&luma, side, side).as_deref(), Some(CARD));
    }

    #[test]
    fn a_field_of_one_cell_is_enough() {
        // Чужие приложения поле вокруг кода урезают; одной клетки хватает
        // и обычному коду на тёмной странице, и перевёрнутому на светлой.
        let (luma, side) = drawn(CARD, 4, 1, 0, 255, 25);
        assert_eq!(read_code(&luma, side, side).as_deref(), Some(CARD));
        let (luma, side) = drawn(CARD, 4, 1, 235, 20, 235);
        assert_eq!(read_code(&luma, side, side).as_deref(), Some(CARD));
    }

    #[test]
    fn reads_what_the_app_itself_draws() {
        let text = "ratatosk:contact?ik=8HDG761GBCM885CSV7XNGRDS&lan=192.168.1.20:40123&name=%D0%90%D0%BB%D0%B8%D1%81%D0%B0";
        let (luma, side) = picture(text, 4);
        assert_eq!(read_code(&luma, side, side).as_deref(), Some(text));
    }

    /// Картинка-файл: серый PGM — его Qt читает без дополнительных модулей.
    fn pgm(luma: &[u8], side: usize, name: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("ratatosk-scan-{}-{name}", std::process::id()));
        let mut bytes = format!("P5\n{side} {side}\n255\n").into_bytes();
        bytes.extend_from_slice(luma);
        std::fs::write(&path, bytes).unwrap();
        path
    }

    #[test]
    fn reads_a_code_from_a_picture_file_small_or_large() {
        let text = "ratatosk:channel?id=3F9A&title=%D0%9D%D0%BE%D0%B2%D0%BE%D1%81%D1%82%D0%B8";
        // Скриншот: код во всю картинку, читается как есть.
        let (luma, side) = picture(text, 4);
        let small = pgm(&luma, side, "small.pgm");
        assert_eq!(super::read_file(&small.to_string_lossy()).as_deref(), Ok(text));
        // И адресом, как его отдаёт окно выбора файла.
        assert_eq!(super::read_file(&format!("file://{}", small.display())).as_deref(), Ok(text));

        // Снимок: картинка больше предела разбора — уменьшается.
        let (luma, side) = picture(text, 40);
        assert!(side as i32 > super::MAX_SIDE, "{side}");
        let large = pgm(&luma, side, "large.pgm");
        assert_eq!(super::read_file(&large.to_string_lossy()).as_deref(), Ok(text));

        for path in [small, large] {
            let _ = std::fs::remove_file(path);
        }
    }

    #[test]
    fn a_picture_without_a_code_says_why() {
        let blank = pgm(&vec![255u8; 200 * 200], 200, "blank.pgm");
        assert_eq!(super::read_file(&blank.to_string_lossy()), Err("QR-код на картинке не найден"));
        let _ = std::fs::remove_file(blank);

        let text_file = std::env::temp_dir().join(format!("ratatosk-scan-{}-note.txt", std::process::id()));
        std::fs::write(&text_file, "не картинка").unwrap();
        assert_eq!(super::read_file(&text_file.to_string_lossy()), Err("Это не картинка"));
        let _ = std::fs::remove_file(text_file);

        assert_eq!(super::read_file("/нет/такого/файла.png"), Err("Файл не прочитался"));
    }

    #[test]
    fn no_code_means_nothing_not_an_error() {
        assert_eq!(read_code(&vec![255u8; 100 * 100], 100, 100), None);
        assert_eq!(read_code(&vec![0u8; 100 * 100], 100, 100), None);
        // Размер не сходится с числом точек — не разбираем.
        assert_eq!(read_code(&[0u8; 10], 100, 100), None);
    }
}
