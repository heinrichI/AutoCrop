// Подключаем модуль std::fmt для реализации типажа Display (аналог ToString в C#)
// В Rust типаж (trait) — это аналог интерфейса в C#/C++, но с возможностью
// предоставлять реализации по умолчанию.
use std::fmt;

/// ## AppError — единый тип ошибок приложения
///
/// Это перечисление (enum) — в Rust аналог union + enum из C/C++.
/// Каждый вариант может хранить свои данные.
///
/// Атрибут `#[derive(Debug)]` автоматически реализует типаж Debug,
/// позволяя выводить значение в отладочном формате через `{:?}`.
/// В C# аналог — переопределение ToString() для отладки.
#[derive(Debug)]
pub enum AppError {
    /// Ошибка ввода-вывода (файл не найден, нет прав доступа и т.д.)
    /// Оборачивает `std::io::Error` — стандартную ошибку ввода-вывода Rust.
    Io(std::io::Error),

    /// Ошибка работы с ZIP-архивом (библиотека `zip`).
    /// Оборачивает `zip::result::ZipError`.
    Zip(zip::result::ZipError),

    /// Ошибка обработки изображения (библиотека `image`).
    /// Оборачивает `image::ImageError`.
    Image(image::ImageError),

    /// Файл имеет неподдерживаемый формат (не .cbz, не .cbr).
    /// Хранит строку с описанием ошибки.
    UnsupportedFormat(String),

    /// Не удалось извлечь файлы из архива (например, 7z не установлен).
    ExtractionFailed(String),

    /// Ошибка пережатия изображения (проблемы с декодированием или кодированием).
    RecompressFailed(String),
}

/// Реализация типажа `Display` — аналог ToString() в C#.
/// Позволяет использовать `{}` (format specifier) для вывода ошибки.
///
/// `impl<T> for T` — это реализация типажа для конкретного типа.
/// `fmt::Formatter<'_>` — ссылка на форматтер с анонимным временем жизни `'_`.
/// В C++ это можно сравнить с оператором `<<` для потока.
impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `match self` — сопоставление с образцом (pattern matching).
        // В Rust нет `switch/case` — `match` обязателен к использованию
        // и компилятор проверяет, что все варианты перечисления обработаны
        // (exhaustive matching).
        match self {
            // `write!` — макрос (macro), форматирует строку в Formatter.
            // `{e}` — автоматическое форматирование через Display.
            // В C# аналог — `f.ToString()` через интерполяцию строк.
            AppError::Io(e) => write!(f, "I/O error: {e}"),
            AppError::Zip(e) => write!(f, "ZIP error: {e}"),
            AppError::Image(e) => write!(f, "Image error: {e}"),
            AppError::UnsupportedFormat(s) => write!(f, "Unsupported format: {s}"),
            AppError::ExtractionFailed(s) => write!(f, "Extraction failed: {s}"),
            AppError::RecompressFailed(s) => write!(f, "Re-compression failed: {s}"),
        }
    }
}

/// Реализация типажа `Error` из стандартной библиотеки Rust.
/// Этот типаж наследуется от `Display` и `Debug`.
/// В C# аналог — наследование от `System.Exception`.
///
/// Метод `source()` возвращает опциональную ссылку на вложенную ошибку.
/// `Option<&(dyn Error + 'static)>` означает:
///   - `Option` — может быть `Some(error)` или `None` (аналог `Nullable<T>` в C#)
///   - `&` — ссылка (заимствование, borrowing) — в C# аналог `ref` или `out`
///   - `dyn Error` — trait object, динамическая диспетчеризация (аналог virtual метода в C++)
///   - `'static` — время жизни, означающее что ссылка действительна всю программу
impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            // Для ошибок-обёрток возвращаем вложенную ошибку.
            // `&**e` — сначала разыменовываем Box<...> или ссылку, потом берём ссылку.
            // На практике: `Some(e)` автоматически приводит ссылку к `&dyn Error`.
            AppError::Io(e) => Some(e),
            AppError::Zip(e) => Some(e),
            AppError::Image(e) => Some(e),
            // Для ошибок с сообщением нет вложенной ошибки — возвращаем `None`.
            AppError::UnsupportedFormat(_) => None,
            AppError::ExtractionFailed(_) => None,
            AppError::RecompressFailed(_) => None,
        }
    }
}

/// Реализация типажа `From` — позволяет автоматически конвертировать
/// `std::io::Error` в `AppError` с помощью `.into()` или оператора `?`.
///
/// В C# это аналог implicit operator или catch-блока, перехватывающего
/// конкретный тип исключения. В Rust же это явное преобразование типов.
impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Io(e)
    }
}

impl From<zip::result::ZipError> for AppError {
    fn from(e: zip::result::ZipError) -> Self {
        AppError::Zip(e)
    }
}

impl From<image::ImageError> for AppError {
    fn from(e: image::ImageError) -> Self {
        AppError::Image(e)
    }
}

/// Псевдоним типа (type alias) — сокращает `Result<T, AppError>` до `Result<T>`.
/// В Rust `Result` — это перечисление с двумя вариантами:
///   - `Ok(T)` — операция выполнена успешно
///   - `Err(E)` — произошла ошибка
/// В C# аналог — `(T Result, Exception Error)` кортеж, но в Rust это встроенная
/// конструкция, которая обязывает обрабатывать ошибки (нет скрытых исключений).
pub type Result<T> = std::result::Result<T, AppError>;
