// ========================================================================
// AutoCrop — утилита для автоматической обрезки границ комикс-архивов
// ========================================================================
//
// Объявление дочерних модулей (submodules). В Rust файловая система
// отображается на структуру модулей: каждый .rs файл в папке src/ —
// это модуль. `mod archive;` ищет файл `archive.rs` или папку
// `archive/mod.rs`. Аналог #include в C/C++ или using в C#, но
// с более строгой иерархией.
mod archive; // модуль для работы с CBZ/CBR архивами
mod crop;    // модуль для обрезки изображений
mod error;  // модуль с типами ошибок
mod gui;    // модуль GUI (drag-and-drop окно)

// Импортируем типы из стандартной библиотеки.
// `use` — аналог `using` в C# или `using namespace` в C++,
// но работает на уровне отдельных имён (а не пространств имён).
use std::path::Path;
use std::process;

// Импортируем типы из других модулей нашего крейта.
// `error::Result` — это псевдоним типа `Result<T, AppError>`.
use error::Result;
use crop::CropConfig;

/// ## process_file — обрабатывает один файл архива
///
/// Эта функция — ядро программы. Она:
///   1. Определяет формат архива (CBZ или CBR)
///   2. Извлекает все страницы
///   3. Обрезает границы каждой страницы
///   4. Упаковывает результат в новый CBZ-файл
///
/// Параметры:
///   - `path: &Path` — путь к входному файлу (заимствование)
///   - `config: &CropConfig` — настройки обрезки (заимствование)
///
/// Возвращает `Result<()>`:
///   - `Ok(())` — успешная обработка
///   - `Err(AppError)` — ошибка с описанием проблемы
///
/// Ключевые особенности Rust:
///   - Параметры-ссылки `&Path` и `&CropConfig` — это заимствования
///     (borrowing). Функция не становится владельцем данных, а только
///     временно их использует. Аналог `const&` в C++ или `in` в C#.
///   - Возвращаемый тип `Result<()>` — вся обработка ошибок явная.
///     В C# мы бы использовали `try-catch`, здесь ошибки — часть
///     сигнатуры функции.
///   - `pub` — функция публичная (доступна другим модулям).
///     В C# аналог — `public static`.
pub fn process_file(path: &Path, config: &CropConfig) -> Result<()> {
    // Определяем формат по расширению файла.
    // `archive::detect_format(path)` — обращаемся к функции из модуля archive.
    // `?` — try-оператор: если detect_format вернул Err, немедленно
    // выходим из process_file с этой ошибкой.
    let format = archive::detect_format(path)?;

    // `{:?}` — формат отладочного вывода (Debug).
    println!("  Detected format: {:?}", format);

    // Извлекаем страницы в зависимости от формата.
    // `match format { ... }` — pattern matching по вариантам перечисления.
    // Компилятор проверяет, что обработаны ВСЕ варианты ArchiveFormat.
    let pages = match format {
        archive::ArchiveFormat::Cbz => archive::extract_cbz(path)?,
        archive::ArchiveFormat::Cbr => archive::extract_cbr(path)?,
    };

    // Если страниц нет — нечего обрабатывать.
    // `pages.is_empty()` — метод Vec (возвращает bool).
    if pages.is_empty() {
        println!("  No image pages found in the archive.");
        return Ok(()); // Ok(()) — успешный результат с пустым значением
    }

    println!("  Found {} pages. Cropping...", pages.len());

    // Обрезаем каждую страницу.
    //
    // `Vec::with_capacity(n)` — создаёт вектор с зарезервированной ёмкостью.
    // Это оптимизация: избегаем множественных перевыделений памяти
    // при добавлении элементов по одному. В C# аналог — указание
    // capacity при создании List<T>.
    let mut cropped_pages = Vec::with_capacity(pages.len());

    // `pages.into_iter()` — преобразует Vec<PageEntry> в итератор,
    // который потребляет (consumes) вектор и передаёт владение
    // каждым элементом в цикл. После этого pages больше недоступен.
    //
    // `.enumerate()` — оборачивает итератор, возвращая кортежи
    // (index, value) на каждом шаге. Аналог `for (i, page) in
    // pages.Select((p, i) => (i, p))` в C#.
    for (i, page) in pages.into_iter().enumerate() {
        // `\r` — возврат каретки для перезаписи строки прогресса.
        print!("\r    Processing page {}/{}...", i + 1, cropped_pages.len() + 1);

        // Принудительно сбрасываем буфер вывода, чтобы прогресс
        // отображался немедленно (а не при накоплении буфера).
        // `use std::io::{Write, stdout}` — импорт внутри функции
        // (локальный импорт, действует до конца блока).
        use std::io::{Write, stdout};
        stdout().flush().ok(); // `.ok()` — игнорируем ошибку сброса

        // Обрабатываем одну страницу.
        // `&page.filename` — заимствование name (не перемещение).
        // `page.data` — ПЕРЕМЕЩАЕМ данные (Vec<u8>) из PageEntry.
        //   После этого page.data пуст, и page частично moved —
        //   страницу нельзя использовать повторно.
        let result = crop::process_page(&page.filename, page.data, config)?;
        cropped_pages.push(result);
    }
    println!("\r    Processed {}/{} pages.", cropped_pages.len(), cropped_pages.len());

    // Генерируем имя выходного файла.
    let output = archive::output_path(path);
    println!("  Writing output: {}", output.display());

    // Упаковываем обрезанные страницы в новый CBZ-архив.
    // `cropped_pages` перемещается (move) в pack_cbz — после
    // этого переменная cropped_pages недействительна.
    archive::pack_cbz(cropped_pages, &output)?;

    println!("  Done!");
    Ok(())
}

/// ## main — точка входа в программу
///
/// В Rust точка входа всегда называется `main` и не имеет параметров
/// (в отличие от C/C++/C#). Аргументы командной строки получаются
/// через `std::env::args()`.
///
/// Функция не возвращает Result — если нужно завершиться с ошибкой,
/// используется `process::exit(1)`.
fn main() {
    // `std::env::args()` — возвращает итератор по аргументам командной строки.
    // Первый аргумент (индекс 0) — имя исполняемого файла (как argv[0] в C/C++).
    // `.collect()` — собирает итератор в коллекцию (здесь Vec<String>).
    // В C# аналог — `args.ToList()`.
    let args: Vec<String> = std::env::args().collect();

    // Если нет аргументов (только имя программы) — показываем GUI.
    if args.len() < 2 {
        // `gui::run_gui()` — запускает drag-and-drop окно.
        // Функция `run_gui` блокирует выполнение до закрытия окна.
        // Внимание: после вызова gui функция main НЕ ВОЗВРАЩАЕТСЯ
        // в код ниже! В Rust нет `return` после gui::run_gui(),
        // потому что gui::run_gui() не возвращает управление
        // (завершает процесс сама). Но если она вернётся,
        // выполнение продолжается — и это баг (нет return).
        // Строго говоря, здесь не хватает `return;` — но это
        // отдельный вопрос, не относящийся к задаче документирования.
        gui::run_gui();
    }

    // Создаём конфигурацию по умолчанию (tolerance = 10).
    // `CropConfig::default()` — статический метод, реализованный
    // через типаж Default. Аналог статического фабричного метода.
    let config = CropConfig::default();

    // Счётчики успешно/неуспешно обработанных файлов.
    // `let mut` — объявление изменяемой переменной.
    // В Rust переменные по умолчанию неизменяемы (immutable)!
    // В C# аналог — `var` без `const` в большинстве случаев mutable.
    let mut success_count = 0;
    let mut fail_count = 0;

    // `args.iter()` — итератор по ссылкам на элементы вектора.
    // `.skip(1)` — пропускаем первый элемент (имя программы).
    // `for arg in ...` — arg имеет тип `&String` (ссылка на строку).
    for arg in args.iter().skip(1) {
        // `Path::new(arg)` — создаёт ссылку на путь из строкового среза.
        // `arg` имеет тип `&String`, и Rust автоматически разыменовывает
        // его до `&str` через типаж Deref. Это называется
        // "deref coercion" — автоматическое приведение ссылок.
        let path = Path::new(arg);

        // Проверяем, существует ли файл на диске.
        // `path.exists()` — метод Path, возвращает bool.
        if !path.exists() {
            // `eprintln!` — макрос вывода в stderr (аналог
            // `Console.Error.WriteLine()` в C#).
            eprintln!("Error: file not found: {arg}");
            fail_count += 1;
            continue; // переходим к следующему аргументу
        }

        println!("Processing: {}", path.display());

        // Обрабатываем файл. Используем match для обработки Result.
        // `match` в Rust обязательно должен быть исчерпывающим
        // (обрабатывать все варианты). Для Result это Ok и Err.
        match process_file(path, &config) {
            Ok(()) => success_count += 1,
            Err(e) => {
                eprintln!("  Error: {e}");
                fail_count += 1;
            }
        }
    }

    // Выводим сводку.
    // `{success_count}` — автоматическая вставка значения в строку.
    println!(
        "\nSummary: {success_count} succeeded, {fail_count} failed."
    );

    // Если были ошибки — завершаемся с ненулевым кодом возврата.
    // `process::exit(1)` — немедленно завершает процесс с кодом 1.
    // В C/C++/C# аналог — `return 1;` из main или Environment.Exit(1).
    if fail_count > 0 {
        process::exit(1);
    }
}
