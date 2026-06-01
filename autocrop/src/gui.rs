// ========================================================================
// Модуль GUI — drag-and-drop окно на базе библиотеки winit
// ========================================================================
//
// `winit` — минималистичная кроссплатформенная библиотека для создания
// окон и обработки событий (аналог GLFW в C++ или SDL, но на Rust).
// Вместо полноценного GUI-фреймворка (как Windows Forms или WPF в C#)
// winit предоставляет только базовое окно и цикл событий.
//
// Для drag-and-drop интерфейса этого достаточно — пользователь бросает
// файлы на окно, программа их обрабатывает.
use winit::event::{Event, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::window::WindowBuilder;

use crate::crop::CropConfig;

/// Запускает GUI-окно, принимающее файлы .cbz/.cbr через drag-and-drop.
///
/// Возвращаемый тип `-> !` — это "never type" (не возвращаемое значение).
/// В Rust `!` означает, что функция никогда не завершается нормально:
/// она входит в бесконечный цикл обработки событий (`event_loop.run(...)`)
/// и выходит только при закрытии окна (что завершает процесс).
///
/// Аналог в C# — метод, который никогда не возвращает управление
/// (например, `Application.Run(form)` в Windows Forms блокирует поток
/// до закрытия формы). В C++ аналог — функция, вызывающая `std::exit()`
/// или входящая в бесконечный цикл.
///
/// Важно: так как функция никогда не возвращается, ей не нужен
/// `return` в main.rs после вызова `gui::run_gui()` — это
/// подсказывает компилятору, что код после вызова мёртвый (dead code).
pub fn run_gui() -> ! {
    // Создаём "цикл событий" (event loop) — основной движок,
    // который получает и распределяет события от ОС (движение мыши,
    // клавиатура, закрытие окна, drag-and-drop и т.д.).
    // `EventLoop::new()` — статический конструктор.
    // В C# аналог — `Application.Run()` или собственный цикл
    // `GetMessage()`/`DispatchMessage()` из WinAPI.
    let event_loop = EventLoop::new();

    // Создаём окно с помощью строителя (Builder pattern).
    // `WindowBuilder::new()` — создаёт строитель окна.
    //   `.with_title(...)` — заголовок окна (строка показывается в заголовке)
    //   `.with_inner_size(...)` — размер окна в логических пикселях
    //   `.build(&event_loop)` — создаёт окно, передавая ссылку на event loop
    //   `.expect("...")` — если создание окна не удалось, паникуем
    //     с сообщением. В C# аналог — `throw new Exception("...")`.
    //
    // `let _window = ...` — имя начинается с `_`, что подавляет
    // предупреждение компилятора о неиспользуемой переменной.
    // Само окно должно жить, пока жив event_loop (winit удерживает
    // его в своих внутренних структурах).
    let _window = WindowBuilder::new()
        .with_title("AutoCrop — Drop .cbz / .cbr files here")
        .with_inner_size(winit::dpi::LogicalSize::new(500.0, 350.0))
        .build(&event_loop)
        .expect("Failed to create window");

    // Конфигурация по умолчанию (будет использоваться при обработке файлов).
    let config = CropConfig::default();

    // Запускаем бесконечный цикл обработки событий.
    // `event_loop.run(move |event, _, control_flow| { ... })`:
    //   - `move` — замыкание (closure) захватывает config по значению
    //     (перемещает владение config внутрь замыкания).
    //   - `|event, _, control_flow|` — параметры замыкания:
    //       * `event` — событие (Event<'_>) с деталями произошедшего
    //       * `_` — второй параметр (EventLoopTarget), не используется
    //       * `control_flow` — изменяемая ссылка на ControlFlow,
    //         которым управляем, как часто опрашивать события
    //
    // `run()` возвращает `!` — никогда не завершается (пока окно не закроют).
    event_loop.run(move |event, _, control_flow| {
        // `ControlFlow::Wait` — ждать следующего события (не тратить CPU).
        // Альтернатива:
        //   - `ControlFlow::Poll` — постоянно опрашивать (для анимаций)
        //   - `ControlFlow::Exit` — завершить цикл
        *control_flow = ControlFlow::Wait;

        // `match event { ... }` — обрабатываем конкретные типы событий.
        // В winit все события — это варианты большого перечисления Event.
        match event {
            // ---- Закрытие окна ----
            // WindowEvent::CloseRequested — пользователь нажал × в заголовке
            // или Alt+F4. Устанавливаем ControlFlow::Exit, чтобы выйти
            // из цикла событий.
            //
            // Синтаксис `..` — игнорирование остальных полей варианта
            // (аналог `_` для отдельных полей). Здесь мы игнорируем
            // `window_id` и вложенные поля.
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }

            // ---- Drag-and-drop файла ----
            // WindowEvent::DroppedFile(path) — пользователь перетащил
            // файл и "бросил" его на окно. `path` имеет тип `PathBuf`.
            Event::WindowEvent {
                event: WindowEvent::DroppedFile(path),
                ..
            } => {
                println!("\n=== Dropped: {} ===", path.display());

                // Проверяем, существует ли файл.
                if path.exists() {
                    // Обрабатываем файл через центральную функцию process_file.
                    // `crate::process_file(...)` — доступ к корневой функции
                    // модуля (из main.rs).
                    //
                    // `if let Err(e) = ...` — если process_file вернул
                    // Err, выполняем блок. Если Ok — ничего не делаем.
                    // Это сокращённая форма match для одного варианта.
                    if let Err(e) = crate::process_file(&path, &config) {
                        eprintln!("  Error: {e}");
                    }
                } else {
                    eprintln!("  File not found: {}", path.display());
                }

                println!("=== Ready for next drop ===");
            }

            // ---- Все остальные события ----
            // `_ => {}` — catch-all: игнорируем всё остальное
            // (движение мыши, отрисовку, клавиатуру и т.д.).
            _ => {}
        }
    })
}
