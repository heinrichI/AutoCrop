// Стандартная библиотека Rust:
//   std::fs::File     — файловый дескриптор (аналог FileStream в C#)
//   std::io::Read     — типаж для чтения байтов (аналог Stream.Read в C#)
//   std::path::Path   — тип для работы с путями файловой системы (кроссплатформенный)
//   std::path::PathBuf — владеемая строка пути (аналог Path в C# / std::filesystem::path в C++)
//   std::process::Command — запуск внешних процессов (аналог Process.Start в C#)
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

// Внутренние модули проекта (crate — крейт, так называется пакет в Rust).
// `crate::` — ссылка на корневой модуль текущего крейта (как проект или solution в C#/C++).
use crate::error::{AppError, Result};
use crate::crop::PageCropResult;

/// ## ArchiveFormat — поддерживаемые форматы входных архивов
///
/// Перечисление без данных (C-like enum), как `enum` в C/C++ или C#.
/// `#[derive(Debug)]` — автоматическая реализация типажа Debug для вывода
/// в отладочном формате.
#[derive(Debug)]
pub enum ArchiveFormat {
    /// Формат CBZ (по сути обычный ZIP-архив)
    Cbz,
    /// Формат CBR (по сути RAR-архив, обрабатывается через внешний 7z)
    Cbr,
}

/// ## PageEntry — одна страница, извлечённая из архива
///
/// Содержит имя файла внутри архива и содержимое в виде байтов.
///
/// В Rust принято использовать `Vec<u8>` для бинарных данных,
/// а не выделять память через `malloc/free` как в C/C++.
/// `Vec<T>` автоматически очищается при выходе из области видимости (RAII).
pub struct PageEntry {
    /// Имя файла страницы внутри архива (например, "page001.jpg")
    pub filename: String,
    /// Содержимое файла (сырые байты изображения)
    pub data: Vec<u8>,
}

/// Определяет формат архива по расширению файла (регистронезависимо).
///
/// Параметры:
///   - `path: &Path` — путь к файлу (ссылка, заимствование)
///
/// Возвращает `Result<ArchiveFormat>` — определённый формат или ошибку,
/// если расширение не поддерживается.
///
/// Ключевые конструкции Rust:
///   - `.and_then(...)` — комбинатор Option: если Option — Some, применяет функцию;
///     если None — возвращает None. Аналог `?.` в C# с продолжением.
///   - `.map(...)` — преобразует значение внутри Option (если Some).
///   - `.unwrap_or_default()` — раскрывает Option: если Some — возвращает значение,
///     если None — возвращает Default::default() (пустую строку "").
///   - `match ext.as_str()` — pattern matching по строке.
pub fn detect_format(path: &Path) -> Result<ArchiveFormat> {
    // Цепочка методов (method chaining):
    // 1. path.extension()        — Option<&OsStr> (может не быть расширения)
    // 2. .and_then(|e| e.to_str()) — Option<&str> (может не быть UTF-8)
    // 3. .map(|e| e.to_lowercase()) — Option<String> (в нижний регистр)
    // 4. .unwrap_or_default()     — String (пустая строка по умолчанию)
    //
    // Замыкание (closure) `|e| e.to_str()` получает каждый элемент
    // из Option и преобразует его. Аналог лямбда-выражения `e => e.ToString()` в C#.
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_default();

    // `match` сравнивает строку с несколькими шаблонами.
    // `"cbz" | "zip"` — паттерн "или": совпадает, если строка равна "cbz" ИЛИ "zip".
    // `_` — catch-all паттерн: всё остальное.
    match ext.as_str() {
        "cbz" | "zip" => Ok(ArchiveFormat::Cbz),
        "cbr" | "rar" => Ok(ArchiveFormat::Cbr),
        _ => Err(AppError::UnsupportedFormat(format!(
            "Unknown archive extension: .{ext}. Expected .cbz or .cbr"
        ))),
    }
}

/// Проверяет, является ли файл изображением по его расширению.
///
/// Параметры:
///   - `filename: &str` — имя файла (срез строки, `&str`)
///
/// Возвращает `true`, если расширение соответствует известному формату изображений.
///
/// `-> bool` — возвращаемый тип функции (булево значение)
fn is_image_file(filename: &str) -> bool {
    let low = filename.to_lowercase();
    // `ends_with()` — метод String/str, проверяет окончание строки.
    // Цепочка `||` — логическое ИЛИ (lazy: вычисляется до первого true).
    low.ends_with(".jpg")
        || low.ends_with(".jpeg")
        || low.ends_with(".png")
        || low.ends_with(".webp")
        || low.ends_with(".gif")
        || low.ends_with(".bmp")
}

/// Извлекает все страницы из CBZ (ZIP) архива.
///
/// Параметры:
///   - `path: &Path` — путь к CBZ-файлу
///
/// Возвращает `Result<Vec<PageEntry>>` — вектор страниц (или ошибку).
///
/// `Vec<PageEntry>` — вектор, динамический массив (аналог `List<PageEntry>` в C#).
/// В Rust вектор автоматически удаляется при выходе из области видимости.
pub fn extract_cbz(path: &Path) -> Result<Vec<PageEntry>> {
    // `File::open(path)` открывает файл (аналог `new FileStream(path, FileMode.Open)` в C#).
    // `?` — если ошибка, немедленно возвращаем её из функции.
    let file = File::open(path)?;

    // Создаём ZIP-архив для чтения на основе открытого файла.
    // `zip::ZipArchive::new(file)` — передаём владение file в ZipArchive.
    let mut archive = zip::ZipArchive::new(file)?;

    // Создаём пустой вектор для результатов.
    // `Vec::<PageEntry>::new()` — с явным указанием типа (турбо-рыба ::<>).
    // `Vec::new()` — обычно тип выводится автоматически.
    let mut entries: Vec<PageEntry> = Vec::new();

    // `archive.len()` — количество записей в архиве.
    // `0..archive.len()` — диапазон от 0 до len-1.
    for i in 0..archive.len() {
        // `archive.by_index(i)` — получаем i-ю запись по индексу.
        // Возвращает `ZipResult<ZipFile<'_>>` — ссылка на данные внутри архива.
        let mut entry = archive.by_index(i)?;
        let filename = entry.name().to_string(); // имя файла внутри архива

        // Пропускаем не-изображения
        if !is_image_file(&filename) {
            continue; // `continue` — переход к следующей итерации цикла
        }

        // Читаем содержимое записи в вектор байт.
        let mut data = Vec::new();
        // `entry.read_to_end(&mut data)` — читает всё до конца.
        // `&mut data` — изменяемая ссылка (mutable borrow) на вектор.
        // В C# аналог — `stream.Read(data)`, но в Rust нужно явно
        // указывать `&mut` для изменяемых заимствований.
        entry.read_to_end(&mut data)?;

        entries.push(PageEntry { filename, data });
    }

    // Сортируем страницы по имени в естественном порядке (natural sort),
    // чтобы "page10" шла после "page2", а не перед ней.
    // `sort_by()` — сортировка с пользовательской функцией сравнения.
    // Замыкание `|a, b| ...` получает две ссылки на элементы вектора.
    entries.sort_by(|a, b| natural_sort_key(&a.filename).cmp(&natural_sort_key(&b.filename)));

    Ok(entries)
}

/// Пытается запустить 7z, проверяя несколько известных расположений.
///
/// Функция ищет `7z.exe` в:
///   - PATH (обычный `7z` в командной строке)
///   - `C:\Program Files\7-Zip\7z.exe`
///   - `C:\Program Files (x86)\7-Zip\7z.exe`
///
/// Параметры:
///   - `path: &Path` — путь к CBR-файлу (архиву)
///   - `out_dir: &Path` — куда извлекать файлы
///
/// Возвращает `std::io::Result<ExitStatus>`:
///   - Ok — 7z был запущен (даже если код возврата ≠ 0)
///   - Err — ни один из кандидатов не найден
///
/// Ключевые конструкции Rust:
///   - `let mut candidates: Vec<String>` — изменяемый вектор строк
///   - `if let Ok(pf) = std::env::var("ProgramFiles")` — если переменная
///     окружения существует, присваиваем её значение pf
///   - `format!("...", expr)` — макрос форматирования строк (аналог `String.Format` в C#)
///   - `candidates.iter()` — итератор по элементам вектора (без забирания владения)
///   - `Command::new(...)` — создание нового процесса
///   - `.arg(...)` — добавление аргумента командной строки
///   - `.status()` — запуск процесса и ожидание завершения, возвращает `io::Result<ExitStatus>`
fn run_7z_with_candidates(path: &Path, out_dir: &Path) -> std::io::Result<std::process::ExitStatus> {
    let mut candidates: Vec<String> = Vec::new();

    // 1. Пытаемся найти 7z в PATH (наиболее вероятно)
    candidates.push("7z".to_string());

    // 2. Если есть переменная %ProgramFiles%, добавляем стандартный путь 64-битной 7-Zip
    // `if let Ok(pf) = std::env::var("ProgramFiles")` — это сокращённая форма match:
    // если Result::Ok — распаковываем значение и выполняем блок.
    // В C# аналог — `if (Environment.GetEnvironmentVariable("ProgramFiles") is string pf)`.
    if let Ok(pf) = std::env::var("ProgramFiles") {
        candidates.push(format!("{}\\7-Zip\\7z.exe", pf));
    }

    // 3. Если есть %ProgramFiles(x86)%, добавляем путь 32-битной 7-Zip
    if let Ok(pf86) = std::env::var("ProgramFiles(x86)") {
        candidates.push(format!("{}\\7-Zip\\7z.exe", pf86));
    }

    // 4. Жёстко заданные пути (fallback на случай проблем с env-переменными)
    // `r"..."` — raw-строка, обратные слеши не экранируются (как @"..." в C#)
    candidates.push(r"C:\Program Files\7-Zip\7z.exe".to_string());
    candidates.push(r"C:\Program Files (x86)\7-Zip\7z.exe".to_string());

    // Перебираем кандидатов по очереди.
    // `candidates.iter()` — создаёт итератор по ссылкам на элементы.
    // `for cand in ...` — итерация по элементам (cand: &String).
    for cand in candidates.iter() {
        // `Command::new(cand)` — создаёт команду (имя исполняемого файла).
        // Цепочка `.arg(...)` добавляет аргументы (аналог ProcessStartInfo.Arguments).
        //
        // Аргументы 7z.exe:
        //   x      — eXtract with full paths
        //   path   — путь к архиву
        //   -o...  — output directory
        //   -y     — отвечать "yes" на все вопросы
        //
        // `.stdout(Stdio::null())` и `.stderr(Stdio::null())` — перенаправляем
        // вывод 7z в никуда (не хотим видеть его в консоли).
        let res = Command::new(cand)
            .arg("x")
            .arg(path)                    // путь к CBR-архиву
            .arg(format!("-o{}", out_dir.display())) // выходной каталог
            .arg("-y")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();                    // запуск и ожидание

        // `res.is_ok()` — проверяет, успешно ли запустился процесс
        // (не путать с кодом возврата! exit code может быть ненулевым,
        // но процесс запустился — это Ok).
        if res.is_ok() {
            return res; // возвращаем результат первого успешно запущенного
        }
    }

    // Ни один кандидат не запустился — возвращаем ошибку "не найден".
    // `std::io::Error::new(kind, message)` — создаём ошибку ввода-вывода.
    Err(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        "7z not found in PATH or common locations",
    ))
}

/// Извлекает страницы из CBR (RAR) архива с помощью внешнего 7z.exe.
///
/// 7z ищется в PATH и стандартных местах установки (см. `run_7z_with_candidates`).
///
/// Параметры:
///   - `path: &Path` — путь к CBR-файлу
///
/// Возвращает `Result<Vec<PageEntry>>` — вектор извлечённых страниц.
///
/// Если 7z не найден, возвращает понятную ошибку с инструкцией установки.
///
/// Обратите внимание: CBR (RAR) — проприетарный формат, в Rust нет
/// стабильной встроенной поддержки RAR, поэтому используется внешний
/// архиватор. Это компромисс: требуется установка 7-Zip, но код проще.
pub fn extract_cbr(path: &Path) -> Result<Vec<PageEntry>> {
    // Создаём временную директорию для извлечения файлов.
    // `tempfile::tempdir()` возвращает `Result<TempDir>`.
    // TempDir автоматически удаляется при выходе из области видимости (RAII).
    // В C# аналог — `using var tempDir = new TempDirectory()`.
    let output_dir = tempfile::tempdir()?;
    let output_path = output_dir.path();

    // Запускаем 7z с перебором кандидатов.
    // `run_7z_with_candidates()` возвращает `io::Result<ExitStatus>`.
    // `.map_err(|e| ...)` — преобразуем io::Error в AppError::ExtractionFailed.
    // `?` — распаковываем ExitStatus или возвращаем ошибку.
    let status = run_7z_with_candidates(path, output_path).map_err(|e| {
        AppError::ExtractionFailed(format!(
            "Failed to run 7z: {}. Make sure 7-Zip is installed and 7z.exe is accessible (e.g. C:\\Program Files\\7-Zip\\7z.exe).",
            e
        ))
    })?;

    // Проверяем код возврата 7z.
    // `status.success()` — true, если exit code = 0.
    if !status.success() {
        return Err(AppError::ExtractionFailed(format!(
            "7z failed with exit code {:?}",
            status.code() // `status.code()` возвращает Option<i32> (может быть None)
        )));
    }

    // Собираем все извлечённые файлы-изображения рекурсивно.
    let mut entries = Vec::new();
    // `&output_path` — ссылка на путь. Передаём её дважды: как корень поиска
    // и как базовый путь для вычисления относительных имён.
    collect_images(&output_path, &mut entries, &output_path)?;

    // Сортируем по имени (natural sort)
    entries.sort_by(|a, b| natural_sort_key(&a.filename).cmp(&natural_sort_key(&b.filename)));

    Ok(entries)
}

/// Рекурсивно собирает все файлы изображений из указанной директории.
///
/// Параметры:
///   - `dir: &Path` — директория для сканирования
///   - `entries: &mut Vec<PageEntry>` — изменяемая ссылка на вектор для результатов
///   - `base: &Path` — базовый путь для вычисления относительных имён
///
/// `&mut Vec<PageEntry>` — изменяемое заимствование (mutable reference).
/// Это аналог `ref`/`out` параметра в C#: функция может модифицировать
/// переданный вектор, но не забирает владение.
///
/// Важное отличие от C++: в Rust может быть только одно изменяемое
/// заимствование (&mut) в области видимости — это предотвращает
/// гонки данных на этапе компиляции.
fn collect_images(dir: &Path, entries: &mut Vec<PageEntry>, base: &Path) -> Result<()> {
    // `std::fs::read_dir(dir)` — читает содержимое директории.
    // Возвращает `io::Result<ReadDir>` (итератор записей).
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?; // распаковываем io::Result<DirEntry>
        let path = entry.path(); // полный путь к файлу/папке

        if path.is_dir() {
            // Если это директория — рекурсивно обходим её.
            collect_images(&path, entries, base)?;
        } else if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            // `path.file_name()` — Option<&OsStr> (имя файла).
            // `.and_then(|n| n.to_str())` — Option<&str> (преобразуем в UTF-8).
            // `if let Some(name) = ...` — если это Some, выполняем блок с name.
            // Это идиома Rust для обработки Option без полного match.
            if is_image_file(name) {
                // Читаем весь файл в память.
                let data = std::fs::read(&path)?;

                // Вычисляем относительный путь от base.
                // `strip_prefix(base)` — убирает префикс пути.
                // Возвращает Result<&Path>; если не получилось — используем полный путь.
                // `.unwrap_or(&path)` — если strip_prefix вернул Err, берём path как есть.
                let rel = path
                    .strip_prefix(base)
                    .unwrap_or(&path)
                    .to_string_lossy() // преобразует Path в Cow<'_, str>
                    .replace('\\', "/"); // нормализация: Windows \ → /

                entries.push(PageEntry {
                    filename: rel,
                    data,
                });
            }
        }
    }
    Ok(())
}

/// Упаковывает обрезанные страницы обратно в CBZ (ZIP) архив.
///
/// Параметры:
///   - `pages: Vec<PageCropResult>` — вектор страниц (владение перемещается)
///   - `dest: &Path` — путь к выходному файлу
///
/// Используется сжатие Stored (без сжатия), так как изображения уже сжаты
/// (JPEG/PNG) и повторное сжатие ZIP не даст выигрыша в размере.
///
/// Возвращает `Result<()>` — единичный тип (пустой кортеж), аналог void в C#/C++.
/// В Rust нет отдельного ключевого слова void — вместо него используется `()`.
pub fn pack_cbz(pages: Vec<PageCropResult>, dest: &Path) -> Result<()> {
    // Создаём новый файл (перезаписывает существующий).
    // `File::create(dest)` — аналог `new FileStream(path, FileMode.Create)` в C#.
    let file = File::create(dest)?;

    // Создаём ZIP-писатель на основе файла.
    // `zip::ZipWriter::new(file)` — передаём владение file в ZipWriter.
    let mut zip = zip::ZipWriter::new(file);

    // Настройки: без сжатия (compression method = Stored).
    // `zip::write::SimpleFileOptions::default()` — настройки по умолчанию.
    // `.compression_method(CompressionMethod::Stored)` — метод "без сжатия".
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored);

    // Перебираем страницы и добавляем их в ZIP.
    // `for page in &pages` — итерация по ссылкам (не перемещая элементы).
    for page in &pages {
        // Начинаем новую запись в ZIP-архиве с именем файла.
        zip.start_file(&page.filename, options)?;
        // Записываем содержимое страницы.
        // `std::io::Write::write_all(&mut zip, &page.data)` — вызываем типаж Write
        // напрямую через полный путь. `&mut zip` — mutable borrow на ZipWriter.
        // `&page.data` — immutable borrow на вектор байт.
        std::io::Write::write_all(&mut zip, &page.data)?;
    }

    // Завершаем запись ZIP-архива (записывает Central Directory и End of Central Directory).
    zip.finish()?;
    Ok(())
}

/// Генерирует имя выходного файла на основе входного.
///
/// Правило: к имени входного файла добавляется суффикс `_cropped`,
/// расширение меняется на `.cbz`.
///
/// Примеры:
///   - "comic.cbz"  → "comic_cropped.cbz"
///   - "comic.cbr"  → "comic_cropped.cbz"
///   - "/path/to/comic.cbz" → "/path/to/comic_cropped.cbz"
///
/// Параметры:
///   - `input: &Path` — путь к исходному файлу
///
/// Возвращает `PathBuf` — владеемый путь (аналог `Path` в C#,
/// но в Rust это отдельный тип, выделенный в куче).
///
/// `Path::new(".")` — создаёт путь из строки (`.` = текущая директория).
/// В Rust многие типы создаются через статические методы, а не конструкторы,
/// потому что Rust не имеет конструкторов классов.
pub fn output_path(input: &Path) -> PathBuf {
    // Извлекаем родительскую директорию.
    // `input.parent()` возвращает `Option<&Path>`.
    // Если файл в корне (без родителя), используем `.` (текущая папка).
    let parent = input.parent().unwrap_or(Path::new("."));

    // Извлекаем имя файла без расширения (file stem).
    // `input.file_stem()` — Option<&OsStr>.
    // `.and_then(|s| s.to_str())` — преобразуем в &str (если не UTF-8 — None).
    // `.unwrap_or("output")` — если не удалось — используем "output".
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");

    // `parent.join(...)` — склеивает путь с именем файла (Path::join).
    // `format!(...)` — макрос форматирования.
    parent.join(format!("{}_cropped.cbz", stem))
}

/// Генерирует ключ для естественной сортировки (natural sort) имён файлов.
///
/// Проблема: строковая сортировка ("1", "10", "2") даёт неверный порядок.
/// Решение: дополняем числовые последовательности ведущими нулями
/// до фиксированной длины (10 цифр), чтобы "2" → "0000000002" > "0000000001".
///
/// Пример:
///   "page2.jpg"  → "page0000000002.jpg"
///   "page10.jpg" → "page0000000010.jpg"
///   "page10.jpg" > "page2.jpg" при лексикографическом сравнении
///
/// Параметры:
///   - `filename: &str` — исходное имя файла
///
/// Возвращает `String` — преобразованное имя для сортировки.
///
/// В C# аналог — можно реализовать через `Regex.Replace` или
/// `StringBuilder`, но в Rust используется явная итерация по символам.
fn natural_sort_key(filename: &str) -> String {
    let mut result = String::new();
    let mut digits = String::new();

    // Итерируем по символам (char) строки.
    // В Rust `.chars()` возвращает итератор Unicode-символов.
    // Это отличается от байтовой итерации как в C/C++.
    for ch in filename.chars() {
        if ch.is_ascii_digit() {
            // Если символ — цифра, накапливаем в буфер digits.
            digits.push(ch);
        } else {
            // Если символ — не цифра, дописываем накопленные цифры
            // с ведущими нулями в результат.
            if !digits.is_empty() {
                // `format!("{:0>10}", digits)` — форматирование:
                //   :0>10 — выравнивание вправо (>), заполнение нулями (0),
                //   общая ширина 10 символов.
                //   digits = "2" → "0000000002"
                result.push_str(&format!("{:0>10}", digits));
                digits.clear(); // очищаем буфер
            }
            // Добавляем не-цифровой символ в результат.
            result.push(ch);
        }
    }

    // Если строка закончилась цифрами — обрабатываем их.
    if !digits.is_empty() {
        result.push_str(&format!("{:0>10}", digits));
    }

    result
}
