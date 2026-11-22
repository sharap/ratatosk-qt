//! Чтение QR-кода с кадра камеры.
//!
//! Камеру держит окно (Qt Multimedia), сюда приходит готовый кадр.
//! Распознаёт `rqrr` — на этом же устройстве: кадр никуда не уходит
//! и нигде не сохраняется.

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
    }
}

use cxx_qt_lib::{QImage, QString};

#[derive(Default)]
pub struct ScannerRust;

/// Больше этого кадр не разбираем: окно присылает его уже уменьшенным,
/// а предел — на случай, если пришлёт не тот.
const MAX_SIDE: i32 = 1024;

/// Длиннее этого текст из кода не берём. Самое длинное, что мы сами кладём
/// в код, — карточка контакта со всеми адресами, и она заметно короче.
const MAX_TEXT: usize = 4096;

impl qobject::Scanner {
    pub fn decode(&self, frame: &QImage) -> QString {
        let (width, height) = (frame.width(), frame.height());
        if frame.is_null() || width < 21 || height < 21 || width > MAX_SIDE || height > MAX_SIDE {
            return QString::default();
        }
        // Яркость точки — по одной на вызов: кадр маленький, а доступа
        // к памяти картинки привязка не даёт.
        let (width, height) = (width as usize, height as usize);
        let mut luma = vec![0u8; width * height];
        for y in 0..height {
            for x in 0..width {
                luma[y * width + x] = frame.pixel_color(x as i32, y as i32).lightness().clamp(0, 255) as u8;
            }
        }
        QString::from(&read_code(&luma, width, height).unwrap_or_default())
    }
}

/// Первый читаемый код на картинке в градациях серого.
pub fn read_code(luma: &[u8], width: usize, height: usize) -> Option<String> {
    if luma.len() != width * height {
        return None;
    }
    let mut prepared = rqrr::PreparedImage::prepare_from_greyscale(width, height, |x, y| luma[y * width + x]);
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
        let code = qrcode::QrCode::new(text.as_bytes()).expect("код");
        let modules = code.width();
        let colors = code.to_colors();
        let side = (modules + 8) * cell;
        let mut luma = vec![255u8; side * side];
        for row in 0..modules {
            for column in 0..modules {
                if colors[row * modules + column] == qrcode::Color::Dark {
                    for y in 0..cell {
                        for x in 0..cell {
                            luma[((row + 4) * cell + y) * side + (column + 4) * cell + x] = 0;
                        }
                    }
                }
            }
        }
        (luma, side)
    }

    #[test]
    fn reads_what_the_app_itself_draws() {
        let text = "ratatosk:contact?ik=8HDG761GBCM885CSV7XNGRDS&lan=192.168.1.20:40123&name=%D0%90%D0%BB%D0%B8%D1%81%D0%B0";
        let (luma, side) = picture(text, 4);
        assert_eq!(read_code(&luma, side, side).as_deref(), Some(text));
    }

    #[test]
    fn no_code_means_nothing_not_an_error() {
        assert_eq!(read_code(&vec![255u8; 100 * 100], 100, 100), None);
        assert_eq!(read_code(&vec![0u8; 100 * 100], 100, 100), None);
        // Размер не сходится с числом точек — не разбираем.
        assert_eq!(read_code(&[0u8; 10], 100, 100), None);
    }
}
