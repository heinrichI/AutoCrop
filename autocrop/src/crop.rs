// Модуль std::io::Cursor — «курсор» в памяти, реализующий типажи Read/Write.
// Позволяет читать/писать Vec<u8> как если бы это был файл.
// В C# аналог — MemoryStream.
use std::io::Cursor;

// Библиотека `image` — основная для работы с изображениями в Rust.
// DynamicImage — изображение с неизвестным заранее типом пикселей (Rgb, Rgba и т.д.).
// GenericImageView — типаж-интерфейс для чтения пикселей из любого изображения.
// Pixel — типаж для работы с отдельными пикселями.
// Rgba<u8> — пиксель с 4 каналами (Red, Green, Blue, Alpha).
use image::{DynamicImage, GenericImageView, Pixel, Rgba};
// ExtendedColorType — цветовой тип для кодера (например, Rgb8, Rgba8).
use image::ExtendedColorType;

use crate::error::{AppError, Result};

/// ## CropConfig — параметры обрезки изображений
///
/// В C# это был бы класс/структура со свойством `Tolerance`.
/// В Rust — структура (struct) с публичными полями.
///
/// `#[derive(Clone, Copy)]` — автоматически реализует типажи Clone и Copy.
/// Clone — аналог ICloneable в C#, позволяет создавать копии через .clone().
/// Copy — маркерный типаж: значения копируются простым копированием битов
/// (как int в C#), а не перемещаются (move). Copy возможен только если
/// все поля тоже Copy.
#[derive(Clone, Copy)]
pub struct CropConfig {
    /// Максимальное отклонение на канал (0-255), при котором пиксель
    /// считается совпадающим с цветом границы.
    /// Значение 10 означает, что пиксели с RGB-отличием до 10/255
    /// всё ещё считаются «фоном». Это компенсирует шум JPEG-сжатия.
    pub tolerance: u8,
}

/// Реализация типажа `Default` — предоставляет значение по умолчанию.
/// В C# аналог — конструктор без параметров.
/// Позволяет использовать `CropConfig::default()` для создания
/// экземпляра со стандартными настройками.
impl Default for CropConfig {
    fn default() -> Self {
        Self { tolerance: 10 }
    }
}

/// Проверяет, совпадает ли пиксель с цветом границы в пределах допуска `tolerance`.
///
/// Параметры:
///   - `pixel: Rgba<u8>` — проверяемый пиксель (передаётся по значению, т.к. Copy)
///   - `border: Rgba<u8>` — цвет границы (тоже по значению)
///   - `tolerance: u8` — максимальное отклонение на каждый из RGB-каналов
///
/// Возвращает `true`, если пиксель считается фоновым (границей).
///
/// Внимание для C#/C++ разработчика:
///   - Параметры типа `Rgba<u8>` передаются по значению (move/copy), а не по ссылке.
///     Это нормально для маленьких типов (4 байта) — копирование быстрее разыменования.
///   - `pixel.channels()` возвращает срез `&[u8]` — ссылку на внутренний массив каналов.
///     В C# аналог — `ReadOnlySpan<byte>`.
///   - Диапазон `0..3` — это синтаксический сахар для `Range<usize>` (0, 1, 2).
fn pixel_matches_border(pixel: Rgba<u8>, border: Rgba<u8>, tolerance: u8) -> bool {
    let channels = pixel.channels();
    let border_channels = border.channels();

    // Проверяем только первые 3 канала (R, G, B), альфа-канал игнорируем.
    // `0..3` — это полуоткрытый диапазон: 0, 1, 2 (3 не включительно).
    for i in 0..3 {
        // Вычисляем абсолютную разницу без использования floating-point.
        // В C#: `Math.Abs(channels[i] - border_channels[i])`.
        // В Rust нет встроенного `abs()` для u8 (тип без знака),
        // поэтому проверяем вручную, какое значение больше.
        let diff = if channels[i] > border_channels[i] {
            channels[i] - border_channels[i]
        } else {
            border_channels[i] - channels[i]
        };
        if diff > tolerance {
            return false; // один канал выходит за допуск — пиксель не фоновый
        }
    }
    true // все каналы в пределах допуска — пиксель считается границей
}

/// Определяет цвет границы (фона) по 4 углам изображения.
///
/// Логика: если фон равномерный, все 4 угла будут примерно одного цвета.
/// Берём среднее арифметическое угловых пикселей.
///
/// Параметр `img: &DynamicImage` — ссылка (&) на изображение. Знак `&`
/// означает заимствование (borrowing): функция берёт данные "в долг",
/// не забирая владение. В C++ это `const DynamicImage*`, в C# — `in DynamicImage`.
///
/// Возвращает `Rgba<u8>` — средний цвет 4 углов.
fn detect_border_color(img: &DynamicImage) -> Rgba<u8> {
    // `dimensions()` возвращает кортеж (width, height).
    // В Rust кортежи — это анонимные структуры, можно деструктурировать:
    // `let (w, h) = ...` — синтаксис деструктуризации (destructuring).
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return Rgba([255, 255, 255, 255]); // fallback для пустых изображений
    }

    // Массив из 4 пикселей по углам изображения.
    // `get_pixel(x, y)` возвращает копию пикселя (Rgba<u8> реализует Copy).
    let corners = [
        img.get_pixel(0, 0),           // левый верхний
        img.get_pixel(w - 1, 0),       // правый верхний
        img.get_pixel(0, h - 1),       // левый нижний
        img.get_pixel(w - 1, h - 1),   // правый нижний
    ];

    // Суммируем R, G, B каналы всех угловых пикселей.
    // Явно указываем тип `u32`, т.к. сумма 4 пикселей × 255 может
    // превысить u8 (макс 255). Rust требует явного приведения типов.
    let mut r_sum: u32 = 0;
    let mut g_sum: u32 = 0;
    let mut b_sum: u32 = 0;

    // `&corners` — заимствование массива (ссылка).
    // `for pixel in &corners` — итерация по ссылкам на элементы массива.
    for pixel in &corners {
        let ch = pixel.channels();
        r_sum += ch[0] as u32; // `as u32` — приведение типа (cast)
        g_sum += ch[1] as u32;
        b_sum += ch[2] as u32;
    }

    let count = corners.len() as u32; // = 4
    // Делим сумму на количество углов → среднее арифметическое.
    // В Rust деление целых чисел — целочисленное (как в C/C++).
    Rgba([
        (r_sum / count) as u8,
        (g_sum / count) as u8,
        (b_sum / count) as u8,
        255, // альфа-канал принудительно = 255 (полностью непрозрачный)
    ])
}

/// Находит прямоугольник обрезки, сканируя изображение от краёв к центру.
///
/// Алгоритм:
///   1. Сверху вниз — ищем первую строку с НЕфоновым пикселем.
///   2. Снизу вверх — последнюю строку с НЕфоновым пикселем.
///   3. Слева направо — первый столбец в диапазоне [top, bottom).
///   4. Справа налево — последний столбец в том же диапазоне.
///
/// Параметры:
///   - `img: &DynamicImage` — заимствованное изображение
///   - `border: Rgba<u8>` — цвет границы (определённый по углам ранее)
///   - `tolerance: u8` — допуск при сравнении пикселей
///
/// Возвращает кортеж `(x, y, width, height)` — координаты и размеры
/// прямоугольника для обрезки.
fn find_crop_bounds(
    img: &DynamicImage,
    border: Rgba<u8>,
    tolerance: u8,
) -> (u32, u32, u32, u32) {
    let (w, h) = img.dimensions();

    // Если изображение слишком маленькое (< 3 пикселей), не обрезаем.
    if w < 3 || h < 3 {
        return (0, 0, w, h);
    }

    // ---- Сканирование сверху вниз ----
    // Ищем первую строку Y, где есть контент (не фоновый пиксель).
    let mut top = 0u32; // `0u32` — литерал с явным указанием типа u32
    for y in 0..h {
        // `0..h` — диапазон (range), не включающий h. Итерация по строкам.
        let mut all_border = true; // предполагаем, что вся строка — фон
        for x in 0..w {
            // Для каждого пикселя в строке проверяем, не отличается ли он от фона.
            let pixel = img.get_pixel(x, y);
            if !pixel_matches_border(pixel, border, tolerance) {
                all_border = false;
                break; // `break` прерывает внутренний цикл for
            }
        }
        if !all_border {
            top = y; // нашли первую строку с контентом
            break;
        }
    }

    // ---- Сканирование снизу вверх ----
    // `(0..h).rev()` — диапазон от 0 до h, но в обратном порядке (h-1, h-2, ..., 0).
    // `rev()` — адаптер итератора (iterator adapter), возвращает обратный итератор.
    let mut bottom = h;
    for y in (0..h).rev() {
        let mut all_border = true;
        for x in 0..w {
            let pixel = img.get_pixel(x, y);
            if !pixel_matches_border(pixel, border, tolerance) {
                all_border = false;
                break;
            }
        }
        if !all_border {
            bottom = y + 1; // +1, потому что y — это последняя строка с контентом
            break;
        }
    }

    // ---- Сканирование слева направо ----
    // Ищем первый столбец с контентом (только в диапазоне [top, bottom)).
    let mut left = 0u32;
    for x in 0..w {
        let mut all_border = true;
        for y in top..bottom {
            let pixel = img.get_pixel(x, y);
            if !pixel_matches_border(pixel, border, tolerance) {
                all_border = false;
                break;
            }
        }
        if !all_border {
            left = x;
            break;
        }
    }

    // ---- Сканирование справа налево ----
    let mut right = w;
    for x in (0..w).rev() {
        let mut all_border = true;
        for y in top..bottom {
            let pixel = img.get_pixel(x, y);
            if !pixel_matches_border(pixel, border, tolerance) {
                all_border = false;
                break;
            }
        }
        if !all_border {
            right = x + 1;
            break;
        }
    }

    // Вычисляем ширину и высоту обрезанного изображения.
    // `saturating_sub(n)` — безопасное вычитание: если результат < 0, возвращает 0.
    // В C# аналог — нужно писать `Math.Max(0, a - b)`.
    // Это предотвращает panic при вычитании с переполнением (underflow).
    let crop_w = right.saturating_sub(left);
    let crop_h = bottom.saturating_sub(top);

    // Если всё изображение оказалось фоном, возвращаем оригинальные размеры.
    if crop_w == 0 || crop_h == 0 {
        return (0, 0, w, h);
    }

    (left, top, crop_w, crop_h)
}

/// Обрезает одно изображение, удаляя одноцветные границы.
///
/// Параметры:
///   - `img: DynamicImage` — изображение (передаётся по значению, владение перемещается)
///   - `config: &CropConfig` — ссылка (заимствование) на конфигурацию
///
/// Возвращает обрезанное изображение `DynamicImage`.
///
/// Примечание о владении (ownership):
/// `img` принимается по значению (не `&img`). Это значит, что функция
/// становится владельцем изображения. После вызова оригинальная переменная
/// больше недоступна — это предотвращает случайное использование исходных данных.
/// В C# аналог — передача с `using` или метод, который потребляет объект.
pub fn crop_image(img: DynamicImage, config: &CropConfig) -> DynamicImage {
    // `&img` — заимствуем img для detect_border_color (он не должен забирать владение).
    let border = detect_border_color(&img);
    let (x, y, w, h) = find_crop_bounds(&img, border, config.tolerance);
    // `crop_imm()` — возвращает новое изображение (не изменяет оригинал).
    // `imm` означает immutable (неизменяемый). В Rust методы могут быть
    // вызваны на неизменяемой ссылке `&self`.
    img.crop_imm(x, y, w, h)
}

/// Проверяет, является ли изображение JPEG-форматом (с Lossy-сжатием),
/// по сигнатуре (magic bytes).
///
/// Параметры:
///   - `data: &[u8]` — срез (slice) байтов исходного файла
///     `&[u8]` — это ссылка на непрерывную область памяти (как `ReadOnlySpan<byte>` в C#)
///
/// Возвращает `true`, если данные начинаются с JPEG-маркера `FF D8 FF`.
fn is_lossy_format(data: &[u8]) -> bool {
    // `starts_with()` — метод типажа, проверяет, начинается ли срез с указанной последовательности.
    // `&[0xFF, 0xD8, 0xFF]` — ссылка на массив байт (JPEG SOI marker = Start Of Image).
    data.starts_with(&[0xFF, 0xD8, 0xFF])
}

/// Обрабатывает одну страницу: декодирует изображение → обрезает границы → пережимает.
///
/// Параметры:
///   - `filename: &str` — имя файла (строка-срез, `&str` — это ссылка на строку).
///     В C# аналог — `ReadOnlySpan<char>` или просто `string`, но `&str` — это
///     взгляд на строку без права модификации (заимствование).
///   - `data: Vec<u8>` — содержимое файла (вектор байт). `Vec<u8>` — аналог `List<byte>` в C#.
///     Передаётся по значению (владение перемещается внутрь функции).
///   - `config: &CropConfig` — конфигурация (заимствование).
///
/// Возвращает `Result<PageCropResult>` — успех с обрезанными данными или ошибку.
///
/// Тип `Result<T, E>` обязателен к обработке: компилятор выдаст warning,
/// если проигнорировать результат. В C# исключения можно не обрабатывать —
/// в Rust такой возможности нет.
pub fn process_page(
    filename: &str,
    data: Vec<u8>,
    config: &CropConfig,
) -> Result<PageCropResult> {
    // `image::load_from_memory()` загружает изображение из памяти.
    // Возвращает `Result<DynamicImage, ImageError>`.
    // `.map_err(|e| ...)` — если ошибка, преобразуем ImageError в AppError.
    // `map_err` — это метод Result, применяет замыкание (closure) только к Err-варианту.
    // Замыкание (closure) в Rust — аналог лямбда-выражения в C#: `|args| expr`.
    //
    // `?` — оператор распространения ошибки (try operator).
    // Если Result — это Err, то `?` немедленно возвращает Err из текущей функции.
    // Если Ok — распаковывает значение.
    // В C# аналог — `throw` в связке с Try-Pattern, но `?` более лаконичен.
    let img = image::load_from_memory(&data).map_err(|e| {
        AppError::RecompressFailed(format!("Failed to decode {filename}: {e}"))
    })?;

    let cropped = crop_image(img, config);

    // Определяем исходный формат (JPEG или нет) по магическим байтам.
    let is_jpeg = is_lossy_format(&data);

    // Создаём пустой Vec<u8> для результата пережатия.
    // `Vec::new()` — статический метод для создания пустого вектора.
    // Аналог `new List<byte>()` в C#.
    let mut output_data: Vec<u8> = Vec::new();

    if is_jpeg {
        // ---- JPEG: пережимаем с качеством 95 ----
        // `Cursor::new(&mut output_data)` — обёртка для записи в Vec<u8> через Write-интерфейс.
        // `&mut output_data` — изменяемая ссылка (mutable borrow), дающая право писать в вектор.
        // В C# аналог — `using var ms = new MemoryStream(outputData)`.
        let mut cursor = Cursor::new(&mut output_data);

        // Создаём JPEG-энкодер с качеством 95 (из 100).
        let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut cursor, 95);

        // Конвертируем обрезанное изображение в RGB8 (без альфа-канала) для JPEG.
        // `to_rgb8()` возвращает `ImageBuffer<Rgb<u8>, Vec<u8>>`.
        let rgb = cropped.to_rgb8();
        let (w, h) = rgb.dimensions();

        // Кодируем изображение в JPEG-поток.
        // `encode(&img, width, height, color_type)` — записывает JPEG.
        // `.map_err(...)?` — преобразуем ошибку и распаковываем Result.
        encoder
            .encode(&rgb, w, h, ExtendedColorType::Rgb8)
            .map_err(|e| {
                AppError::RecompressFailed(format!("Failed to encode {filename}: {e}"))
            })?;
    } else {
        // ---- Не JPEG: сохраняем как PNG ----
        let mut cursor = Cursor::new(&mut output_data);
        // `write_to()` — метод DynamicImage, кодирует в указанный формат.
        // `&mut cursor` — mutable reference к Cursor (реализует Write).
        // `image::ImageFormat::Png` — вариант перечисления формата.
        cropped
            .write_to(&mut cursor, image::ImageFormat::Png)
            .map_err(|e| {
                AppError::RecompressFailed(format!("Failed to encode {filename}: {e}"))
            })?;
    }

    // Ok(...) — оборачивает значение в Result::Ok.
    // В C# это было бы `return new Result<PageCropResult>(...)`.
    Ok(PageCropResult {
        filename: filename.to_string(), // `to_string()` — копирует &str в String
        data: output_data,              // перемещаем владение output_data в структуру
    })
}

/// Результат обрезки одной страницы.
/// Содержит имя файла и пережатые байты изображения.
/// `String` в Rust — аналог `string` в C#. Владеет данными в куче (heap-allocated).
/// `Vec<u8>` — аналог `List<byte>` или `byte[]` в C#.
pub struct PageCropResult {
    /// Имя оригинального файла внутри архива (например, "page001.jpg")
    pub filename: String,
    /// Байты обрезанного и пережатого изображения
    pub data: Vec<u8>,
}
