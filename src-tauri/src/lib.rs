mod detect;
mod guide;
mod journal;
mod machine;
mod settings;
mod win;

use machine::{Event, Front, Fx, Machine, Phase};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, PhysicalPosition, PhysicalSize,
    WebviewUrl,
    WebviewWindow, WebviewWindowBuilder, WindowEvent,
};

const SQUARE: &str = "square";
const MENU: &str = "menu";
const NOTES: &str = "notes";
const MARGIN: f64 = 24.0;
const MENU_WIDTH: f64 = 420.0;
const MENU_HEIGHT: f64 = 320.0;

static LAYOUT_TICKET: AtomicU64 = AtomicU64::new(0);
const DRAG_PX: f64 = 4.0;
const PAD_LEFT: f64 = 8.0;
const PAD_TOP: f64 = 8.0;
const PAD_SIZE: f64 = 36.0;

struct Model {
    machine: Machine,
    opacity: f64,
    progress: journal::Progress,
    guide: Option<guide::Guide>,
    guide_dir: Option<std::path::PathBuf>,
    guide_error: Option<String>,
    square_frame: Option<settings::Frame>,
    notes_frame: Option<settings::Frame>,
    slide_index: usize,
    zone_key: String,
    notes_open: bool,
    notes_creating: bool,
    notes_locked: bool,
    notes_click_through: bool,
    armed: bool,
    lock_press: bool,
    dragging: bool,
    press_cursor: (i32, i32),
    press_window: (i32, i32),
    press_size: (i32, i32),
    press_scale: f64,
    resize_edge: Option<String>,
    resize_label: String,
    drag_label: String,
    tick: u32,
    campaign_sent: bool,
    click_through: bool,
    suppress_focus_until: std::time::Instant,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            let app = app.clone();
            std::thread::spawn(move || {
                let handle = app.clone();
                let _ = app.run_on_main_thread(move || on_second_instance(&handle));
            });
        }))
        .setup(|app| {
            let saved = settings::load();
            let square_frame = saved.square.clone();
            let restore_notes = saved.notes_open;
            app.manage(Arc::new(Mutex::new(Model {
                machine: Machine::new(),
                opacity: saved.opacity,
                progress: saved.progress,
                guide: None,
                guide_dir: saved.guide_dir,
                guide_error: None,
                square_frame: saved.square,
                notes_frame: saved.notes,
                slide_index: 0,
                zone_key: String::new(),
                notes_open: false,
                notes_creating: false,
                notes_locked: true,
                notes_click_through: false,
                armed: false,
                lock_press: false,
                dragging: false,
                press_cursor: (0, 0),
                press_window: (0, 0),
                press_size: (0, 0),
                press_scale: 1.0,
                resize_edge: None,
                resize_label: SQUARE.to_string(),
                drag_label: SQUARE.to_string(),
                tick: 0,
                campaign_sent: false,
                click_through: false,
                suppress_focus_until: std::time::Instant::now(),
            })));

            let square = build_square(app.handle())?;
            if let Some(frame) = square_frame {
                apply_frame_square(&square, &frame);
                let held = models(app.handle());
                let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
                model.machine.user_moved = true;
                model.machine.placed = true;
            } else {
                place_initial(app.handle(), &square);
            }
            bind_square_focus(app.handle(), &square);
            show_without_stealing_focus(&square);
            restore_saved_guide(app.handle());
            if restore_notes {
                let handle = app.handle().clone();
                std::thread::spawn(move || apply_notes(&handle, true));
            }
            install_tray(app.handle())?;
            emit_state(app.handle());

            let handle = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_millis(32));
                tick(&handle);
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            begin_padlock,
            begin_notes_lock,
            begin_drag,
            begin_resize,
            open_menu,
            return_to_app,
            set_opacity,
            set_guide,
            pick_guide,
            reload_guide,
            forget_guide,
            step_slide,
            set_notes,
            notes_ready,
            menu_ready,
            square_ready,
            quit
        ])
        .run(tauri::generate_context!())
        .expect("le cadre n'a pas pu démarrer");
}

fn build_square(app: &AppHandle) -> Result<WebviewWindow, tauri::Error> {
    WebviewWindowBuilder::new(app, SQUARE, WebviewUrl::App("index.html".into()))
        .title("Campain Helper")
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(true)
        .min_inner_size(160.0, 160.0)
        .visible(false)
        .skip_taskbar(false)
        .always_on_top(false)
        .inner_size(360.0, 360.0)
        .build()
}

fn bind_square_focus(app: &AppHandle, square: &WebviewWindow) {
    let handle = app.clone();
    square.on_window_event(move |event| match event {
        WindowEvent::Focused(true) => on_square_focused(&handle),
        WindowEvent::Focused(false) => on_square_blurred(&handle),
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => capture_layout(&handle),
        _ => {}
    });
}

fn on_square_focused(app: &AppHandle) {
    let effects = {
        let held = models(app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        if std::time::Instant::now() < model.suppress_focus_until
            || model.machine.phase == Phase::Menu
            || model.dragging
            || model.armed
            || win::left_button_down()
        {
            return;
        }
        if model.machine.phase == Phase::Locked || model.machine.phase == Phase::Minimized {
            model.machine.on(Event::Front(Front::Square))
        } else {
            Vec::new()
        }
    };
    apply(app, effects);
}

fn on_square_blurred(app: &AppHandle) {
    let phase = {
        let held = models(app);
        let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        if model.notes_creating
            || model.armed
            || model.machine.phase == Phase::Menu
            || model.machine.phase == Phase::Moving
        {
            return;
        }
        model.machine.phase
    };
    if phase != Phase::Unlocked {
        return;
    }
    let front = sample_front(app);
    if front == Front::Square || front == Front::Notes {
        return;
    }
    apply(app, {
        let held = models(app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.machine.on(Event::Front(front))
    });
}

fn on_second_instance(app: &AppHandle) {
    if menu_visible(app) {
        if let Some(menu) = app.get_webview_window(MENU) {
            let _ = menu.unminimize();
            let _ = menu.show();
            let _ = menu.set_focus();
        }
        return;
    }
    let Some(square) = app.get_webview_window(SQUARE) else {
        return;
    };
    {
        let held = models(app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.suppress_focus_until = std::time::Instant::now() + Duration::from_millis(800);
        if model.machine.phase == Phase::Minimized {
            model.machine.phase = Phase::Locked;
        }
    }
    let _ = square.set_always_on_top(true);
    show_without_stealing_focus(&square);
    set_click_through(app, true);
    emit_state(app);
}

fn tick(app: &AppHandle) {
    let cursor = win::cursor_pos();
    let button_down = win::left_button_down();
    let front = sample_front(app);
    let mut effects = Vec::new();
    let mut move_to = None;
    let mut move_label = String::new();
    let mut resize_to = None;
    let mut resize_label = String::new();
    let mut notes_lock_sync = None;
    let follow;
    {
        let held = models(app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.tick = model.tick.wrapping_add(1);
        follow = model.tick % 16 == 0;
        let mut skip_front = false;
        if model.lock_press {
            let dx = cursor.0 - model.press_cursor.0;
            let dy = cursor.1 - model.press_cursor.1;
            let scale = model.press_scale.max(1.0);
            let moved = ((dx * dx + dy * dy) as f64) > (DRAG_PX * scale).powi(2);
            if !button_down {
                let notes_lock = model.drag_label == NOTES;
                model.lock_press = false;
                if !moved {
                    skip_front = true;
                    if notes_lock {
                        model.notes_locked = !model.notes_locked;
                        notes_lock_sync = Some(model.notes_locked);
                    } else {
                        effects.extend(model.machine.on(Event::ShortClick));
                    }
                }
            }
        } else if model.armed {
            let dx = cursor.0 - model.press_cursor.0;
            let dy = cursor.1 - model.press_cursor.1;
            let scale = model.press_scale.max(1.0);
            let moved = ((dx * dx + dy * dy) as f64) > (DRAG_PX * scale).powi(2);
            let notes_drag = model.drag_label == NOTES;
            if moved && !model.dragging {
                model.dragging = true;
                if !notes_drag {
                    effects.extend(model.machine.on(Event::DragBegan));
                }
            }
            if !button_down {
                model.armed = false;
                if model.dragging {
                    model.dragging = false;
                    if !notes_drag {
                        effects.extend(model.machine.on(Event::DragEnded));
                    }
                }
            } else if model.dragging {
                move_label = model.drag_label.clone();
                move_to = Some((model.press_window.0 + dx, model.press_window.1 + dy));
            }
        }
        if let Some(edge) = model.resize_edge.clone() {
            if !button_down {
                model.resize_edge = None;
            } else {
                let dx = cursor.0 - model.press_cursor.0;
                let dy = cursor.1 - model.press_cursor.1;
                let min = (160.0 * model.press_scale.max(1.0)).round() as i32;
                resize_label = model.resize_label.clone();
                resize_to = Some(resized(
                    &edge,
                    dx,
                    dy,
                    model.press_window,
                    model.press_size,
                    min,
                ));
            }
        }
        if !skip_front
            && model.tick % 8 == 0
            && model.machine.phase != Phase::Menu
            && !model.armed
            && !model.lock_press
            && !model.notes_creating
            && model.resize_edge.is_none()
        {
            effects.extend(model.machine.on(Event::Front(front)));
        }
        if !skip_front
            && front == Front::Client
            && model.notes_open
            && !model.notes_locked
            && !model.armed
            && !model.lock_press
        {
            model.notes_locked = true;
            notes_lock_sync = Some(true);
        }
    }
    if let Some((x, y)) = move_to {
        let label = if move_label.is_empty() {
            SQUARE
        } else {
            move_label.as_str()
        };
        if let Some(window) = app.get_webview_window(label) {
            if label == NOTES {
                if let Ok(hwnd) = window.hwnd() {
                    win::move_no_activate(hwnd.0 as isize, x, y);
                }
            } else {
                let _ = window.set_position(PhysicalPosition::new(x, y));
            }
        }
    }
    if let Some((x, y, width, height)) = resize_to {
        let label = if resize_label.is_empty() {
            SQUARE
        } else {
            resize_label.as_str()
        };
        if let Some(window) = app.get_webview_window(label) {
            if label == NOTES {
                if let Ok(hwnd) = window.hwnd() {
                    win::size_no_activate(hwnd.0 as isize, x, y, width, height);
                }
            } else {
                let _ = window.set_position(PhysicalPosition::new(x, y));
                let _ = window.set_size(tauri::PhysicalSize::new(width as u32, height as u32));
            }
        }
    }
    apply(app, effects);
    if let Some(locked) = notes_lock_sync {
        sync_notes_lock(app, locked);
        if !locked {
            if let Some(notes) = app.get_webview_window(NOTES) {
                let _ = notes.set_focus();
            }
        }
    }
    if front == Front::Notes {
        keep_square_with_notes(app);
    }
    let (hit_test, keep_top, notes_gate, notes_locked_open) = {
        let held = models(app);
        let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        let phase = model.machine.phase;
        let notes_gate = model.notes_open && !model.armed && !model.lock_press;
        (
            phase == Phase::Locked && !model.armed && !model.lock_press,
            matches!(phase, Phase::Locked | Phase::Moving),
            notes_gate.then_some(model.notes_locked),
            model.notes_open && model.notes_locked,
        )
    };
    if hit_test && !button_down {
        let over = app
            .get_webview_window(SQUARE)
            .is_some_and(|window| cursor_over_padlock(&window, cursor));
        set_click_through(app, !over);
    }
    if let Some(notes_locked) = notes_gate {
        if !button_down {
            if notes_locked {
                let over = app
                    .get_webview_window(NOTES)
                    .is_some_and(|window| cursor_over_padlock(&window, cursor));
                set_notes_click_through(app, !over);
            } else {
                set_notes_click_through(app, false);
            }
        }
    }
    if keep_top {
        let app = app.clone();
        let _ = app.clone().run_on_main_thread(move || reassert_topmost(&app));
    }
    if notes_locked_open {
        notes_set_topmost(app, true);
    }
    if follow {
        follow_campaign(app);
    }
}

fn follow_campaign(app: &AppHandle) {
    let found = {
        let held = models(app);
        let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.progress.log_path.clone()
    };
    let path = match found {
        Some(path) => path,
        None => match win::client_install_dir() {
            Some(dir) => {
                let path = dir.join("logs").join("Client.txt");
                let held = models(app);
                let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
                model.progress.log_path = Some(path.clone());
                path
            }
            None => {
                emit_campaign_once(app);
                return;
            }
        },
    };
    let offset = {
        let held = models(app);
        let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.progress.file_offset
    };
    let chunk = match read_new_lines(&path, offset) {
        Ok(chunk) => chunk,
        Err(error) => {
            eprintln!("lecture du journal {} : {error}", path.display());
            let held = models(app);
            let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
            model.progress.log_path = None;
            model.progress.file_offset = 0;
            emit_campaign_once(app);
            return;
        }
    };
    let Some((text, next_offset)) = chunk else {
        emit_campaign_once(app);
        return;
    };
    let snapshot = {
        let held = models(app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        let changed = model.progress.ingest(&text);
        model.progress.file_offset = next_offset;
        if !changed && model.campaign_sent {
            return;
        }
        model.campaign_sent = true;
        (model.progress.clone(), changed)
    };
    if snapshot.1 {
        if let Err(error) = persist_settings(app) {
            eprintln!("écriture du suivi : {error}");
        }
    }
    emit_campaign(app, &snapshot.0);
    emit_slide(app);
}

fn emit_campaign_once(app: &AppHandle) {
    let progress = {
        let held = models(app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        if model.campaign_sent {
            return;
        }
        model.campaign_sent = true;
        model.progress.clone()
    };
    emit_campaign(app, &progress);
    emit_slide(app);
}

fn emit_campaign(app: &AppHandle, progress: &journal::Progress) {
    if let Some(square) = app.get_webview_window(SQUARE) {
        let _ = square.emit("campaign", progress.view());
    }
}

fn current_face(app: &AppHandle) -> Option<guide::SlideView> {
    let held = models(app);
    let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
    let guide = model.guide.clone()?;
    let key = format!(
        "{}|{}",
        model.progress.zone_id, model.progress.zone_name
    );
    if model.zone_key != key {
        model.zone_key = key;
        model.slide_index = guide.matched_index(&model.progress.zone_name, &model.progress.zone_id);
    }
    let name = model.progress.zone_name.clone();
    let id = model.progress.zone_id.clone();
    let index = model.slide_index;
    Some(guide.face(&name, &id, index))
}

fn emit_slide(app: &AppHandle) {
    let Some(view) = current_face(app) else {
        return;
    };
    for label in [SQUARE, NOTES] {
        if let Some(window) = app.get_webview_window(label) {
            let _ = window.emit("slide", &view);
        }
    }
}

fn read_new_lines(path: &std::path::Path, offset: u64) -> Result<Option<(String, u64)>, String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    let len = file.metadata().map_err(|error| error.to_string())?.len();
    let resume = if len < offset { 0 } else { offset };
    if len == resume {
        return Ok(None);
    }
    let skip_partial_head = resume == 0 && len > 2_000_000;
    let start = if skip_partial_head { len - 2_000_000 } else { resume };
    file.seek(SeekFrom::Start(start))
        .map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if skip_partial_head {
        let Some(index) = bytes.iter().position(|byte| *byte == b'\n') else {
            return Ok(None);
        };
        bytes.drain(..=index);
    }
    let end = if bytes.ends_with(b"\n") {
        bytes.len()
    } else if let Some(index) = bytes.iter().rposition(|byte| *byte == b'\n') {
        index + 1
    } else {
        return Ok(None);
    };
    let unread = (bytes.len() - end) as u64;
    let text = String::from_utf8_lossy(&bytes[..end]).into_owned();
    Ok(Some((text, len - unread)))
}

fn reassert_topmost(app: &AppHandle) {
    let keep = {
        let held = models(app);
        let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        matches!(model.machine.phase, Phase::Locked | Phase::Moving)
    };
    if !keep {
        return;
    }
    let Some(square) = app.get_webview_window(SQUARE) else {
        return;
    };
    let Ok(hwnd) = square.hwnd() else {
        return;
    };
    win::set_topmost(hwnd.0 as isize, true);
}

fn cursor_over_padlock(window: &WebviewWindow, cursor: (i32, i32)) -> bool {
    let Ok(origin) = window.inner_position() else {
        return false;
    };
    let Ok(scale) = window.scale_factor() else {
        return false;
    };
    pad_hole(origin.x as f64, origin.y as f64, scale).contains(cursor.0 as f64, cursor.1 as f64)
}

struct Hole {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl Hole {
    fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.left && x <= self.right && y >= self.top && y <= self.bottom
    }
}

fn pad_hole(origin_x: f64, origin_y: f64, scale: f64) -> Hole {
    let left = origin_x + PAD_LEFT * scale;
    let top = origin_y + PAD_TOP * scale;
    let size = PAD_SIZE * scale;
    Hole {
        left,
        top,
        right: left + size,
        bottom: top + size,
    }
}

#[tauri::command]
fn square_ready(app: AppHandle) {
    let (opacity, loaded, progress) = {
        let held = models(&app);
        let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        (model.opacity, model.guide.is_some(), model.progress.clone())
    };
    emit_state(&app);
    emit_opacity(&app, opacity);
    emit_guide(&app, loaded);
    emit_campaign(&app, &progress);
    emit_slide(&app);
}

fn sample_front(app: &AppHandle) -> Front {
    let Some(bits) = win::foreground_hwnd() else {
        return Front::Other;
    };
    let bits = win::root_hwnd(bits);
    if hwnd_is(app, MENU, bits) {
        return Front::Menu;
    }
    if hwnd_is(app, SQUARE, bits) {
        return Front::Square;
    }
    if hwnd_is(app, NOTES, bits) {
        return Front::Notes;
    }
    if win::is_client(bits) {
        Front::Client
    } else {
        Front::Other
    }
}

fn hwnd_is(app: &AppHandle, label: &str, bits: isize) -> bool {
    let Some(window) = app.get_webview_window(label) else {
        return false;
    };
    let Ok(hwnd) = window.hwnd() else {
        return false;
    };
    hwnd.0 as isize == bits
}

#[tauri::command]
fn begin_padlock(app: AppHandle) -> Result<(), String> {
    app.clone()
        .run_on_main_thread(move || arm_padlock(&app))
        .map_err(|error| error.to_string())
}

fn arm_padlock(app: &AppHandle) {
    let Some(square) = app.get_webview_window(SQUARE) else {
        return;
    };
    let scale = square.scale_factor().unwrap_or(1.0);
    let held = models(app);
    let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
    if model.machine.phase == Phase::Menu || model.armed || model.lock_press {
        return;
    }
    model.lock_press = true;
    model.dragging = false;
    model.drag_label = SQUARE.to_string();
    model.press_cursor = win::cursor_pos();
    model.press_scale = scale;
}

#[tauri::command]
fn begin_notes_lock(app: AppHandle) -> Result<(), String> {
    app.clone()
        .run_on_main_thread(move || arm_notes_lock(&app))
        .map_err(|error| error.to_string())
}

fn arm_notes_lock(app: &AppHandle) {
    let Some(notes) = app.get_webview_window(NOTES) else {
        return;
    };
    let scale = notes.scale_factor().unwrap_or(1.0);
    let held = models(app);
    let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
    if !model.notes_open || model.machine.phase == Phase::Menu || model.armed || model.lock_press {
        return;
    }
    model.lock_press = true;
    model.dragging = false;
    model.drag_label = NOTES.to_string();
    model.press_cursor = win::cursor_pos();
    model.press_scale = scale;
}

#[tauri::command]
fn begin_drag(app: AppHandle, target: Option<String>) -> Result<(), String> {
    let label = match target.as_deref() {
        Some(NOTES) => NOTES.to_string(),
        _ => SQUARE.to_string(),
    };
    app.clone()
        .run_on_main_thread(move || arm_drag(&app, &label))
        .map_err(|error| error.to_string())
}

fn arm_drag(app: &AppHandle, label: &str) {
    let Some(window) = app.get_webview_window(label) else {
        return;
    };
    let Ok(position) = window.outer_position() else {
        return;
    };
    let scale = window.scale_factor().unwrap_or(1.0);
    let held = models(app);
    let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
    let allowed = if label == NOTES {
        model.notes_open && !model.notes_locked && model.machine.phase != Phase::Menu
    } else {
        model.machine.phase == Phase::Unlocked
    };
    if !allowed || model.armed || model.lock_press {
        return;
    }
    model.armed = true;
    model.dragging = false;
    model.drag_label = label.to_string();
    model.press_cursor = win::cursor_pos();
    model.press_window = (position.x, position.y);
    model.press_scale = scale;
}

#[tauri::command]
fn begin_resize(app: AppHandle, edge: String, target: Option<String>) -> Result<(), String> {
    let label = match target.as_deref() {
        Some(NOTES) => NOTES.to_string(),
        _ => SQUARE.to_string(),
    };
    let allowed = {
        let held = models(&app);
        let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        if label == NOTES {
            model.notes_open && !model.notes_locked && model.machine.phase != Phase::Menu
        } else {
            model.machine.phase == Phase::Unlocked
        }
    };
    if !allowed {
        return Ok(());
    }
    app.clone()
        .run_on_main_thread(move || arm_resize(&app, &edge, &label))
        .map_err(|error| error.to_string())
}

fn arm_resize(app: &AppHandle, edge: &str, label: &str) {
    let Some(window) = app.get_webview_window(label) else {
        return;
    };
    let Ok(position) = window.outer_position() else {
        return;
    };
    let Ok(size) = window.outer_size() else {
        return;
    };
    let scale = window.scale_factor().unwrap_or(1.0);
    let held = models(app);
    let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
    let allowed = if label == NOTES {
        model.notes_open && !model.notes_locked && model.machine.phase != Phase::Menu
    } else {
        model.machine.phase == Phase::Unlocked
    };
    if !allowed {
        return;
    }
    model.armed = false;
    model.dragging = false;
    model.resize_edge = Some(edge.to_string());
    model.resize_label = label.to_string();
    model.press_cursor = win::cursor_pos();
    model.press_window = (position.x, position.y);
    model.press_size = (size.width as i32, size.height as i32);
    model.press_scale = scale;
}

fn resized(
    edge: &str,
    dx: i32,
    dy: i32,
    start: (i32, i32),
    size: (i32, i32),
    min: i32,
) -> (i32, i32, i32, i32) {
    let west = edge.contains('w');
    let east = edge.contains('e');
    let north = edge.contains('n');
    let south = edge.contains('s');
    let mut width = size.0;
    let mut height = size.1;
    if east {
        width += dx;
    }
    if west {
        width -= dx;
    }
    if south {
        height += dy;
    }
    if north {
        height -= dy;
    }
    width = width.max(min);
    height = height.max(min);
    let x = if west {
        start.0 + size.0 - width
    } else {
        start.0
    };
    let y = if north {
        start.1 + size.1 - height
    } else {
        start.1
    };
    (x, y, width, height)
}

#[tauri::command]
fn open_menu(app: AppHandle) -> Result<(), String> {
    let effects = {
        let held = models(&app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.machine.on(Event::OpenMenu)
    };
    if effects.is_empty() {
        return Ok(());
    }
    apply_later(&app, effects);
    Ok(())
}

#[tauri::command]
fn return_to_app(app: AppHandle) {
    let effects = {
        let held = models(&app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.machine.on(Event::CloseMenu)
    };
    apply_later(&app, effects);
}

#[tauri::command]
fn set_guide(app: AppHandle, files: Vec<String>) -> Result<(), String> {
    let guide = guide::Guide::parse(&files)?;
    store_guide(&app, guide, None);
    Ok(())
}

#[tauri::command]
fn pick_guide(app: AppHandle) -> Result<bool, String> {
    let (sender, receiver) = std::sync::mpsc::channel();
    let handle = app.clone();
    app.run_on_main_thread(move || {
        let owner = handle
            .get_webview_window(MENU)
            .and_then(|window| window.hwnd().ok())
            .map(|hwnd| hwnd.0 as isize);
        let result = win::pick_json_dir(owner);
        enable_app_windows(&handle);
        let _ = sender.send(result);
    })
    .map_err(|error| error.to_string())?;
    let Some(dir) = receiver.recv().map_err(|error| error.to_string())?? else {
        return Ok(false);
    };
    load_guide_dir(&app, dir)?;
    persist_settings(&app)?;
    Ok(true)
}

#[tauri::command]
fn reload_guide(app: AppHandle) -> Result<(), String> {
    let dir = {
        let held = models(&app);
        let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model
            .guide_dir
            .clone()
            .ok_or_else(|| "aucun guide chargé".to_string())?
    };
    match load_guide_dir(&app, dir) {
        Ok(()) => Ok(()),
        Err(error) => {
            {
                let held = models(&app);
                let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
                model.guide_error = Some(error.clone());
            }
            emit_guide_place(&app);
            Err(error)
        }
    }
}

#[tauri::command]
fn forget_guide(app: AppHandle) -> Result<(), String> {
    {
        let held = models(&app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.guide_dir = None;
        model.guide_error = None;
    }
    persist_settings(&app)?;
    emit_guide_place(&app);
    Ok(())
}

#[tauri::command]
fn step_slide(app: AppHandle, delta: i32) {
    {
        let held = models(&app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        let Some(guide) = &model.guide else {
            return;
        };
        let count = guide.slide_count(&model.progress.zone_name, &model.progress.zone_id);
        if count == 0 {
            return;
        }
        model.slide_index = guide::shift(model.slide_index, delta, count);
    }
    emit_slide(&app);
}

#[tauri::command]
fn set_notes(app: AppHandle, open: bool) -> Result<(), String> {
    // WebView2 se bloque si la fenêtre naît dans la commande ou dans un événement du fil UI.
    std::thread::spawn(move || apply_notes(&app, open));
    Ok(())
}

fn apply_notes(app: &AppHandle, open: bool) {
    {
        let held = models(app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        if open && !model.notes_open {
            model.notes_locked = true;
            model.notes_click_through = false;
        }
        if !open {
            model.notes_locked = true;
        }
        model.notes_open = open;
    }
    if open {
        if notes_may_show(app) {
            if let Err(error) = open_notes_window(app) {
                eprintln!("fenêtre de texte : {error}");
                let held = models(app);
                let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
                model.notes_open = false;
                drop(model);
                emit_notes(app, false);
                return;
            }
        }
    } else {
        notes_follow(app, false, false);
    }
    let opacity = models(app)
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .opacity;
    emit_opacity(app, opacity);
    emit_slide(app);
    emit_notes(app, open);
    if open {
        sync_notes_lock(app, true);
    }
    schedule_layout_save(app);
}

fn store_guide(app: &AppHandle, guide: guide::Guide, dir: Option<std::path::PathBuf>) {
    {
        let held = models(app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.guide = Some(guide);
        if dir.is_some() {
            model.guide_dir = dir;
        }
        model.guide_error = None;
        model.zone_key.clear();
    }
    emit_guide(app, true);
    emit_slide(app);
    emit_guide_place(app);
}

fn load_guide_dir(app: &AppHandle, dir: std::path::PathBuf) -> Result<(), String> {
    let mut files = Vec::new();
    let entries = std::fs::read_dir(&dir).map_err(|error| error.to_string())?;
    for entry in entries {
        let path = entry.map_err(|error| error.to_string())?.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        files.push(std::fs::read_to_string(&path).map_err(|error| error.to_string())?);
    }
    if files.is_empty() {
        return Err("aucun JSON dans ce dossier".to_string());
    }
    let guide = guide::Guide::parse(&files)?;
    store_guide(app, guide, Some(dir));
    Ok(())
}

fn install_tray(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let quit = MenuItem::with_id(app, "quit", "Fermer", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&quit])?;
    let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png"))?;
    TrayIconBuilder::new()
        .icon(icon)
        .tooltip("Campain Helper")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|_app, event| {
            if event.id.as_ref() == "quit" {
                std::process::exit(0);
            }
        })
        .on_tray_icon_event(|tray, event| {
            let open = matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } | TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                }
            );
            if !open {
                return;
            }
            let app = tray.app_handle().clone();
            let _ = app.clone().run_on_main_thread(move || reveal_from_tray(&app));
        })
        .build(app)?;
    Ok(())
}

fn reveal_from_tray(app: &AppHandle) {
    {
        let held = models(app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.machine.phase = Phase::Unlocked;
    }
    enable_app_windows(app);
    if let Some(menu) = app.get_webview_window(MENU) {
        let _ = menu.hide();
    }
    if let Some(square) = app.get_webview_window(SQUARE) {
        let _ = square.set_always_on_top(false);
        let _ = square.show();
        set_click_through(app, false);
        let _ = square.set_focus();
    }
    present_notes(app);
    emit_state(app);
}

fn enable_app_windows(app: &AppHandle) {
    for label in [SQUARE, MENU, NOTES] {
        let Some(window) = app.get_webview_window(label) else {
            continue;
        };
        let Ok(hwnd) = window.hwnd() else {
            continue;
        };
        win::enable_window(hwnd.0 as isize);
    }
}

fn notes_may_show(app: &AppHandle) -> bool {
    let phase = {
        let held = models(app);
        let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.machine.phase
    };
    if matches!(phase, Phase::Menu | Phase::Minimized) {
        return false;
    }
    app.get_webview_window(SQUARE)
        .and_then(|window| window.is_visible().ok())
        .unwrap_or(false)
}

fn present_notes(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let open = {
            let held = models(&app);
            let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
            model.notes_open
        };
        if !open {
            return;
        }
        if let Err(error) = open_notes_window(&app) {
            eprintln!("fenêtre de texte : {error}");
            return;
        }
        let opacity = models(&app)
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .opacity;
        emit_opacity(&app, opacity);
        emit_slide(&app);
    });
}

fn open_notes_window(app: &AppHandle) -> Result<(), String> {
    let fresh = app.get_webview_window(NOTES).is_none();
    ensure_notes(app)?;
    if fresh {
        let frame = {
            let held = models(app);
            let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
            model.notes_frame.clone()
        };
        if let Some(frame) = frame {
            if let Some(notes) = app.get_webview_window(NOTES) {
                apply_frame_notes(&notes, &frame);
            }
        } else {
            place_notes_left(app);
        }
    }
    if let Some(notes) = app.get_webview_window(NOTES) {
        show_without_stealing_focus(&notes);
    }
    let top = {
        let held = models(app);
        let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        matches!(model.machine.phase, Phase::Locked | Phase::Moving)
    };
    notes_set_topmost(app, top);
    let later = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        let opacity = models(&later)
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .opacity;
        emit_opacity(&later, opacity);
        emit_slide(&later);
    });
    Ok(())
}

fn notes_follow(app: &AppHandle, show: bool, topmost: bool) {
    let open = {
        let held = models(app);
        let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.notes_open
    };
    let Some(notes) = app.get_webview_window(NOTES) else {
        return;
    };
    if !open || !show {
        let _ = notes.hide();
        if let Ok(hwnd) = notes.hwnd() {
            win::hide_in_place(hwnd.0 as isize);
        }
        return;
    }
    show_without_stealing_focus(&notes);
    if let Ok(hwnd) = notes.hwnd() {
        win::set_topmost(hwnd.0 as isize, topmost);
    }
}

fn square_set_topmost(app: &AppHandle, on: bool) {
    let Some(square) = app.get_webview_window(SQUARE) else {
        return;
    };
    let Ok(hwnd) = square.hwnd() else {
        return;
    };
    win::set_topmost(hwnd.0 as isize, on);
}

fn keep_square_with_notes(app: &AppHandle) {
    let (open, top, hidden) = {
        let held = models(app);
        let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        (
            model.notes_open,
            matches!(model.machine.phase, Phase::Locked | Phase::Moving),
            matches!(model.machine.phase, Phase::Minimized | Phase::Menu),
        )
    };
    if !open || hidden {
        return;
    }
    if let Some(square) = app.get_webview_window(SQUARE) {
        if !square.is_visible().unwrap_or(false) {
            show_without_stealing_focus(&square);
        }
        square_set_topmost(app, top);
    }
    notes_set_topmost(app, top);
}

fn notes_set_topmost(app: &AppHandle, on: bool) {
    let open = {
        let held = models(app);
        let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.notes_open
    };
    if !open {
        return;
    }
    let Some(notes) = app.get_webview_window(NOTES) else {
        return;
    };
    let Ok(hwnd) = notes.hwnd() else {
        return;
    };
    win::set_topmost(hwnd.0 as isize, on);
}

fn ensure_notes(app: &AppHandle) -> Result<(), String> {
    if app.get_webview_window(NOTES).is_some() {
        return Ok(());
    }
    {
        let held = models(app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.notes_creating = true;
    }
    let built = WebviewWindowBuilder::new(app, NOTES, WebviewUrl::App("notes.html".into()))
        .title("Texte")
        .inner_size(400.0, 500.0)
        .min_inner_size(220.0, 220.0)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .skip_taskbar(true)
        .always_on_top(false)
        .visible(false)
        .build();
    {
        let held = models(app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.notes_creating = false;
    }
    let notes = built.map_err(|error| error.to_string())?;
    let handle = app.clone();
    notes.on_window_event(move |event| match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            close_notes(&handle);
        }
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => capture_layout(&handle),
        _ => {}
    });
    Ok(())
}

fn close_notes(app: &AppHandle) {
    {
        let held = models(app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.notes_open = false;
    }
    notes_follow(app, false, false);
    emit_notes(app, false);
    schedule_layout_save(app);
}

fn place_notes_left(app: &AppHandle) {
    let Some(notes) = app.get_webview_window(NOTES) else {
        return;
    };
    let Some(square) = app.get_webview_window(SQUARE) else {
        let _ = notes.center();
        return;
    };
    let Ok(origin) = square.outer_position() else {
        return;
    };
    let Ok(size) = notes.outer_size() else {
        return;
    };
    let mut x = origin.x - size.width as i32 - 12;
    let mut y = origin.y;
    if let Ok(square_size) = square.outer_size() {
        if let Ok(Some(monitor)) = app.monitor_from_point(origin.x as f64, origin.y as f64) {
            let area = monitor.work_area();
            let min_x = area.position.x;
            let min_y = area.position.y;
            let max_x = min_x + area.size.width as i32 - size.width as i32;
            let max_y = min_y + area.size.height as i32 - size.height as i32;
            if x < min_x {
                x = origin.x + square_size.width as i32 + 12;
            }
            x = x.clamp(min_x, max_x.max(min_x));
            y = y.clamp(min_y, max_y.max(min_y));
        }
    }
    if let Ok(hwnd) = notes.hwnd() {
        win::move_no_activate(hwnd.0 as isize, x, y);
    }
}

#[tauri::command]
fn notes_ready(app: AppHandle) -> guide::SlideView {
    let opacity = models(&app)
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .opacity;
    emit_opacity(&app, opacity);
    emit_notes_phase(&app);
    current_face(&app).unwrap_or(guide::SlideView {
        image: None,
        label: None,
        text: String::new(),
        index: 0,
        count: 0,
        missing: true,
        blocks: Vec::new(),
        general: Vec::new(),
    })
}

fn emit_guide(app: &AppHandle, loaded: bool) {
    if let Some(square) = app.get_webview_window(SQUARE) {
        let _ = square.emit("guide", loaded);
    }
}

fn emit_notes_phase(app: &AppHandle) {
    let locked = models(app)
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .notes_locked;
    let phase = if locked { "locked" } else { "unlocked" };
    if let Some(notes) = app.get_webview_window(NOTES) {
        let _ = notes.emit("notes-phase", phase);
    }
}

fn sync_notes_lock(app: &AppHandle, locked: bool) {
    emit_notes_phase(app);
    notes_set_topmost(app, locked);
    set_notes_click_through(app, locked);
}

fn emit_notes(app: &AppHandle, open: bool) {
    for label in [SQUARE, MENU] {
        if let Some(window) = app.get_webview_window(label) {
            let _ = window.emit("notes", open);
        }
    }
}

#[tauri::command]
fn set_opacity(app: AppHandle, opacity: f64) -> Result<(), String> {
    let value = settings::clamp_opacity(opacity);
    {
        let held = models(&app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.opacity = value;
    }
    persist_settings(&app)?;
    emit_opacity(&app, value);
    Ok(())
}

fn persist_settings(app: &AppHandle) -> Result<(), String> {
    let (opacity, progress, guide_dir, square, notes, notes_open) = {
        let held = models(app);
        let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        (
            model.opacity,
            model.progress.clone(),
            model.guide_dir.clone(),
            model.square_frame.clone(),
            model.notes_frame.clone(),
            model.notes_open,
        )
    };
    settings::store(
        opacity,
        &progress,
        guide_dir.as_deref(),
        square.as_ref(),
        notes.as_ref(),
        notes_open,
    )
}

fn frame_of(window: &WebviewWindow) -> Option<settings::Frame> {
    if !window.is_visible().unwrap_or(false) {
        return None;
    }
    let position = window.outer_position().ok()?;
    let size = window.outer_size().ok()?;
    let frame = settings::Frame {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    };
    if frame.width < 80 || frame.height < 80 {
        None
    } else {
        Some(frame)
    }
}

fn capture_layout(app: &AppHandle) {
    let square = app.get_webview_window(SQUARE).and_then(|window| frame_of(&window));
    let notes = app.get_webview_window(NOTES).and_then(|window| frame_of(&window));
    {
        let held = models(app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        if let Some(frame) = square {
            model.square_frame = Some(frame);
        }
        if let Some(frame) = notes {
            model.notes_frame = Some(frame);
        }
    }
    schedule_layout_save(app);
}

fn schedule_layout_save(app: &AppHandle) {
    let ticket = LAYOUT_TICKET.fetch_add(1, Ordering::Relaxed) + 1;
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(400));
        if LAYOUT_TICKET.load(Ordering::Relaxed) != ticket {
            return;
        }
        if let Err(error) = persist_settings(&app) {
            eprintln!("écriture de la disposition : {error}");
        }
    });
}

fn apply_frame_square(window: &WebviewWindow, frame: &settings::Frame) {
    let _ = window.set_position(PhysicalPosition::new(frame.x, frame.y));
    let _ = window.set_size(PhysicalSize::new(frame.width, frame.height));
}

fn apply_frame_notes(window: &WebviewWindow, frame: &settings::Frame) {
    if let Ok(hwnd) = window.hwnd() {
        win::size_no_activate(
            hwnd.0 as isize,
            frame.x,
            frame.y,
            frame.width as i32,
            frame.height as i32,
        );
    }
}

fn restore_saved_guide(app: &AppHandle) {
    let dir = {
        let held = models(app);
        let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        model.guide_dir.clone()
    };
    let Some(dir) = dir else {
        return;
    };
    if !dir.is_dir() {
        {
            let held = models(app);
            let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
            model.guide_dir = None;
            model.guide_error = None;
        }
        if let Err(error) = persist_settings(app) {
            eprintln!("oubli du guide disparu : {error}");
        }
        return;
    }
    if let Err(error) = load_guide_dir(app, dir) {
        eprintln!("guide retenu : {error}");
        {
            let held = models(app);
            let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
            model.guide_error = Some(error);
        }
    }
}

#[derive(Clone, serde::Serialize)]
struct GuidePlace {
    name: Option<String>,
    error: Option<String>,
}

fn guide_place(app: &AppHandle) -> GuidePlace {
    let held = models(app);
    let model = held.lock().unwrap_or_else(|poison| poison.into_inner());
    let name = model.guide_dir.as_ref().and_then(|path| {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
    });
    GuidePlace {
        name,
        error: model.guide_error.clone(),
    }
}

fn emit_guide_place(app: &AppHandle) {
    if let Some(menu) = app.get_webview_window(MENU) {
        let _ = menu.emit("guide-place", guide_place(app));
    }
}

#[tauri::command]
fn quit(app: AppHandle) {
    let phase = models(&app)
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .machine
        .phase;
    if phase == Phase::Unlocked {
        // exit() ne fait que poster un message. Si le fil de la fenêtre est bloqué, le processus reste.
        std::process::exit(0);
    }
}

fn apply_later(app: &AppHandle, effects: Vec<Fx>) {
    if effects.is_empty() {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || apply(&handle, effects));
    });
}

fn apply(app: &AppHandle, effects: Vec<Fx>) {
    if effects.is_empty() {
        return;
    }
    for effect in effects {
        match effect {
            Fx::FocusSquare => {
                enable_app_windows(app);
                if let Some(square) = app.get_webview_window(SQUARE) {
                    let _ = square.show();
                    let _ = square.set_focus();
                    set_click_through(app, false);
                }
                present_notes(app);
            }
            Fx::ReleaseFocus => {
                if !win::focus_client() {
                    win::focus_shell();
                }
            }
            Fx::IgnoreClicks(ignore) => {
                set_click_through(app, ignore);
            }
            Fx::Topmost(on) => {
                square_set_topmost(app, on);
                notes_set_topmost(app, on);
            }
            Fx::Minimize => {
                if let Some(square) = app.get_webview_window(SQUARE) {
                    let _ = square.set_always_on_top(false);
                    if let Ok(hwnd) = square.hwnd() {
                        win::hide_in_place(hwnd.0 as isize);
                    }
                }
                notes_follow(app, false, false);
            }
            Fx::Restore => {
                if let Some(square) = app.get_webview_window(SQUARE) {
                    let _ = square.set_always_on_top(true);
                    show_without_stealing_focus(&square);
                    set_click_through(app, true);
                }
                notes_follow(app, true, true);
            }
            Fx::HideSquare => {
                if let Some(square) = app.get_webview_window(SQUARE) {
                    let _ = square.set_skip_taskbar(true);
                    let _ = square.hide();
                }
                notes_follow(app, false, false);
            }
            Fx::ShowMenu => {
                if let Err(error) = show_menu(app) {
                    eprintln!("ouverture du menu : {error}");
                }
            }
            Fx::CloseMenu => {
                if let Some(menu) = app.get_webview_window(MENU) {
                    let _ = menu.hide();
                }
            }
            Fx::PlaceOnce => {
                if let Some(square) = app.get_webview_window(SQUARE) {
                    place_on_client(app, &square, false);
                }
            }
        }
    }
    emit_state(app);
}

fn show_menu(app: &AppHandle) -> Result<(), tauri::Error> {
    if let Some(menu) = app.get_webview_window(MENU) {
        position_menu(app, &menu)?;
        menu.show()?;
        menu.set_focus()?;
        emit_menu_state(app);
        return Ok(());
    }
    let menu = WebviewWindowBuilder::new(app, MENU, WebviewUrl::App("menu.html".into()))
        .title("Campain Helper")
        .inner_size(MENU_WIDTH, MENU_HEIGHT)
        .min_inner_size(360.0, 280.0)
        .resizable(true)
        .decorations(true)
        .always_on_top(false)
        .visible(false)
        .build()?;
    position_menu(app, &menu)?;
    let handle = app.clone();
    menu.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            return_to_app(handle.clone());
        }
    });
    menu.show()?;
    Ok(())
}

#[tauri::command]
fn menu_ready(app: AppHandle) {
    emit_menu_state(&app);
}

fn emit_menu_state(app: &AppHandle) {
    let held = models(app);
    let model = held
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    let opacity = model.opacity;
    let open = model.notes_open;
    drop(model);
    emit_opacity(app, opacity);
    emit_notes(app, open);
    emit_guide_place(app);
}

fn position_menu(app: &AppHandle, menu: &WebviewWindow) -> Result<(), tauri::Error> {
    let Some(square) = app.get_webview_window(SQUARE) else {
        let _ = menu.center();
        return Ok(());
    };
    let origin = square.outer_position()?;
    let Some(monitor) = app.monitor_from_point(origin.x as f64, origin.y as f64)? else {
        let _ = menu.center();
        return Ok(());
    };
    let scale = monitor.scale_factor();
    let width = MENU_WIDTH;
    let height = MENU_HEIGHT;
    let monitor_x = monitor.position().x as f64 / scale;
    let monitor_y = monitor.position().y as f64 / scale;
    let monitor_w = monitor.size().width as f64 / scale;
    let monitor_h = monitor.size().height as f64 / scale;
    let x = monitor_x + (monitor_w - width) / 2.0;
    let y = monitor_y + (monitor_h - height) / 2.0;
    menu.set_position(LogicalPosition::new(x, y))?;
    menu.set_size(LogicalSize::new(width, height))?;
    Ok(())
}

fn place_initial(app: &AppHandle, square: &WebviewWindow) {
    if win::client_anchor().is_some() {
        place_on_client(app, square, true);
        {
            let held = models(app);
            let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
            model.machine.placed = true;
        }
        let _ = square.set_always_on_top(true);
        return;
    }
    if let Some(monitor) = app.primary_monitor().ok().flatten() {
        place_on_monitor(square, &monitor, true);
    }
}

fn place_on_client(app: &AppHandle, square: &WebviewWindow, apply_size: bool) {
    let Some((x, y)) = win::client_anchor() else {
        return;
    };
    let Some(monitor) = app.monitor_from_point(x as f64, y as f64).ok().flatten() else {
        return;
    };
    place_on_monitor(square, &monitor, apply_size);
}

fn place_on_monitor(square: &WebviewWindow, monitor: &tauri::Monitor, apply_size: bool) {
    let scale = monitor.scale_factor();
    let logical_width = monitor.size().width as f64 / scale;
    let side = (logical_width * 0.15 * 1.25).round().max(160.0);
    let width = if apply_size {
        side
    } else {
        current_inner_width(square, side)
    };
    if apply_size {
        let _ = square.set_size(LogicalSize::new(side, side));
    }
    let x = monitor.position().x as f64 / scale + logical_width - width - MARGIN;
    let y = monitor.position().y as f64 / scale + MARGIN;
    let _ = square.set_position(LogicalPosition::new(x, y));
}

fn current_inner_width(square: &WebviewWindow, fallback: f64) -> f64 {
    let Ok(size) = square.inner_size() else {
        return fallback;
    };
    let Ok(scale) = square.scale_factor() else {
        return fallback;
    };
    if scale <= 0.0 {
        return fallback;
    }
    size.width as f64 / scale
}

fn show_without_stealing_focus(square: &WebviewWindow) {
    let Ok(hwnd) = square.hwnd() else {
        let _ = square.show();
        return;
    };
    win::show_no_activate(hwnd.0 as isize);
}

fn set_notes_click_through(app: &AppHandle, ignore: bool) {
    let open = {
        let held = models(app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        if !model.notes_open || model.notes_click_through == ignore {
            return;
        }
        model.notes_click_through = ignore;
        true
    };
    if !open {
        return;
    }
    if let Some(notes) = app.get_webview_window(NOTES) {
        if let Ok(hwnd) = notes.hwnd() {
            win::set_pass_through(hwnd.0 as isize, ignore);
        }
    }
}

fn set_click_through(app: &AppHandle, ignore: bool) {
    {
        let held = models(app);
        let mut model = held.lock().unwrap_or_else(|poison| poison.into_inner());
        if model.click_through == ignore {
            return;
        }
        model.click_through = ignore;
    }
    if let Some(square) = app.get_webview_window(SQUARE) {
        if let Ok(hwnd) = square.hwnd() {
            win::set_pass_through(hwnd.0 as isize, ignore);
        }
    }
}

fn emit_state(app: &AppHandle) {
    let phase = match models(app)
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .machine
        .phase
    {
        Phase::Locked | Phase::Moving | Phase::Minimized => "locked",
        Phase::Unlocked => "unlocked",
        Phase::Menu => "menu",
    };
    if let Some(square) = app.get_webview_window(SQUARE) {
        let _ = square.emit("phase", phase);
    }
}

fn emit_opacity(app: &AppHandle, opacity: f64) {
    for label in [SQUARE, MENU, NOTES] {
        if let Some(window) = app.get_webview_window(label) {
            let _ = window.emit("opacity", opacity);
        }
    }
}

fn menu_visible(app: &AppHandle) -> bool {
    app.get_webview_window(MENU)
        .and_then(|window| window.is_visible().ok())
        .unwrap_or(false)
}

fn models(app: &AppHandle) -> Arc<Mutex<Model>> {
    Arc::clone(&app.state::<Arc<Mutex<Model>>>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locked_click_is_only_the_padlock() {
        let scale = 1.75;
        let pad = pad_hole(1992.0, -12.0, scale);
        assert!(pad.contains(pad.left + 2.0, pad.top + 2.0));
        let middle_x = 1992.0 + 580.0 / 2.0;
        let middle_y = -12.0 + 431.0 / 2.0;
        assert!(!pad.contains(middle_x, middle_y));
    }
}
