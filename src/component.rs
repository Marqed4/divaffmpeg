use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

use ansi_to_tui::IntoText;
use ratatui::prelude::*;
use ratatui::widgets::Paragraph;

use crate::styles;

static DOC: &str = "https://marqed.it/DivaFFMPEG";
static GITHUB: &str = "https://GitHub.com/Marqed4";
static YOUTUBE: &str = "https://Youtube.com/Marqed";

fn footer_raw() -> String {
    format!(
        "\x1b[38;5;213m\x1b[1m🐙 {}\x1b[22m\x1b[39m   \x1b[38;5;219m\x1b[1m📖 {}\x1b[22m\x1b[39m   \x1b[38;5;205m\x1b[1m▶ {}\x1b[22m\x1b[39m",
        GITHUB, DOC, YOUTUBE
    )
}

pub fn social_footer_hyperlinks(width: u16, height: u16) -> Paragraph<'static> {
    return Paragraph::new(styles::link(width, height).render(&footer_raw()).as_bytes().into_text().unwrap());
}

// Ratatui redraws the buffer cell-by-cell and has no concept of OSC-8, so a real
// clickable link can't be handed to it through Paragraph/into_text and that's why it gets stripped.
// This renders the identical, already-centered line and wraps each URL in a raw OSC-8
// sequence so it's printed straight to the terminal plz see 'main.rs' instead of through ratatui.
pub fn social_footer_overlay(width: u16, height: u16) -> String {
    let rendered: String = styles::link(width, height).render(&footer_raw());

    rendered
        .replace(GITHUB, &hyperlink(GITHUB))
        .replace(DOC, &hyperlink(DOC))
        .replace(YOUTUBE, &hyperlink(YOUTUBE))
}

fn hyperlink(url: &str) -> String {
    format!("\x1b]8;;{url}\x1b\\{url}\x1b]8;;\x1b\\")
}

//                      <-- CONTEXT HINT BAR + JOB STATUS -->
// The field helpers in video.rs record, while a frame is drawn, what is focused and
// what the paths look like. `flush_hint` (called once per frame from main.rs) then
// draws the key-hint line and the status line from that, so every screen gets them
// without each one wiring it up. All of it is reset by `begin_frame`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FocusKind { None, Text, Choice, Run }

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TabSet { Video, Audio, Image }

struct StatusLine { text: String, finished: bool, failed: bool }

thread_local! {
    static FOCUS: Cell<FocusKind> = Cell::new(FocusKind::None);
    static EDITING: Cell<bool> = Cell::new(false);
    static HINT_AREA: Cell<Option<Rect>> = Cell::new(None);
    static STATUS_AREA: Cell<Option<Rect>> = Cell::new(None);
    static STATUS: RefCell<Option<StatusLine>> = RefCell::new(None);
    static PATHS_SEEN: Cell<u8> = Cell::new(0);
    static PATHS_EMPTY: Cell<bool> = Cell::new(false);
    static OUTPUT_TEXT: RefCell<String> = RefCell::new(String::new());
    static RUN_BLOCKED: Cell<bool> = Cell::new(false);
    static FLASH: RefCell<Option<(String, Instant)>> = RefCell::new(None);
    static LOG_PATH: RefCell<String> = RefCell::new(String::new());
}

pub fn set_log_path(path: &str) { LOG_PATH.with(|p| *p.borrow_mut() = path.to_string()); }

pub fn begin_frame() {
    FOCUS.with(|v| v.set(FocusKind::None));
    EDITING.with(|v| v.set(false));
    HINT_AREA.with(|v| v.set(None));
    STATUS_AREA.with(|v| v.set(None));
    STATUS.with(|v| *v.borrow_mut() = None);
    PATHS_SEEN.with(|v| v.set(0));
    PATHS_EMPTY.with(|v| v.set(false));
    OUTPUT_TEXT.with(|v| v.borrow_mut().clear());
    RUN_BLOCKED.with(|v| v.set(false));
}

pub fn note_focus(kind: FocusKind, editing: bool) {
    FOCUS.with(|v| v.set(kind));
    EDITING.with(|v| v.set(editing));
}

/// Called for every text field. By convention the first two on a screen are the
/// input and output paths; those are the ones a job can't start without.
pub fn note_path(text: &str) {
    let n = PATHS_SEEN.with(|v| { let n = v.get().saturating_add(1); v.set(n); n });
    if n <= 2 {
        if text.trim().is_empty() { PATHS_EMPTY.with(|v| v.set(true)); }
        if n == 2 { OUTPUT_TEXT.with(|v| *v.borrow_mut() = text.trim().to_string()); }
    }
}

pub fn paths_empty() -> bool { PATHS_EMPTY.with(|v| v.get()) }

pub fn note_run_blocked() { RUN_BLOCKED.with(|v| v.set(true)); }

/// True when the focused field is run and a path it needs is empty, i.e. ENTER
/// would make `start_*` return without doing anything.
pub fn run_blocked() -> bool { RUN_BLOCKED.with(|v| v.get()) }

pub fn flash_blocked() {
    FLASH.with(|f| *f.borrow_mut() = Some((
        "Can't start yet: fill in both the input and the output path first.".to_string(),
        Instant::now(),
    )));
}

pub fn note_status_areas(hint: Rect, status: Rect, text: String, finished: bool) {
    let failed = { let l = text.to_lowercase(); l.contains("fail") || l.contains("error") };
    HINT_AREA.with(|v| v.set(Some(hint)));
    STATUS_AREA.with(|v| v.set(Some(status)));
    STATUS.with(|v| *v.borrow_mut() = Some(StatusLine { text, finished, failed }));
}

fn key(s: &str) -> String { format!("\x1b[38;5;218m\x1b[1m{s}\x1b[22m\x1b[39m") }

pub fn flush_hint(frame: &mut Frame<'_>) {
    if let (Some(hint), Some(status_area)) = (HINT_AREA.with(|v| v.get()), STATUS_AREA.with(|v| v.get())) {
        let flash = FLASH.with(|f| match &*f.borrow() {
            Some((m, t)) if t.elapsed() < Duration::from_secs(4) => Some(m.clone()),
            _ => None,
        });
        let editing = EDITING.with(|v| v.get());
        let text = if let Some(m) = flash {
            format!("\x1b[38;5;203m\x1b[1m⚠ {m}\x1b[22m\x1b[39m")
        } else if editing {
            format!("✎ typing  •  {} or {} when done  •  {} completes a file path", key("ENTER"), key("ESC"), key("TAB"))
        } else {
            match FOCUS.with(|v| v.get()) {
                FocusKind::Text => format!("{} types in this field  •  {}/{} next or previous field  •  {} back to menu", key("ENTER"), key("A"), key("D"), key("ESC")),
                FocusKind::Choice => format!("{}/{} changes the value ▲▼  •  {}/{} next or previous field  •  {} back to menu", key("W"), key("S"), key("A"), key("D"), key("ESC")),
                FocusKind::Run if paths_empty() => format!("Not ready: fill in the input and output paths first  •  {}/{} go back to them", key("A"), key("D")),
                FocusKind::Run => format!("{} starts the job  •  {}/{} go back to the fields  •  {} back to menu", key("ENTER"), key("A"), key("D"), key("ESC")),
                FocusKind::None => format!("{}/{} move between fields  •  {} back to menu", key("A"), key("D"), key("ESC")),
            }
        };
        frame.render_widget(
            Paragraph::new(styles::left_directions(hint.width, hint.height).render(&text).as_bytes().into_text().unwrap()),
            hint,
        );

        STATUS.with(|s| {
            if let Some(s) = &*s.borrow() {
                let mut line = s.text.clone();
                if s.finished {
                    let out = OUTPUT_TEXT.with(|v| v.borrow().clone());
                    if !out.is_empty() { line.push_str(&format!("  •  output: {out}")); }
                }
                if s.finished || s.failed {
                    let log = LOG_PATH.with(|v| v.borrow().clone());
                    if !log.is_empty() { line.push_str(&format!("  •  log: {log}")); }
                }
                frame.render_widget(
                    Paragraph::new(styles::left_directions(status_area.width, status_area.height).render(&line).as_bytes().into_text().unwrap()),
                    status_area,
                );
            }
        });
    }
}

//                      <-- MENU ROW LABELS + TAB DESCRIPTIONS -->
const LABEL_COLS: u16 = 9;

/// Draws "Tools" / "Guides" labels at the left of the two tab rows and returns the
/// rects the tab rows should now draw into.
pub fn render_tab_row_labels(frame: &mut Frame<'_>, tools: Rect, guides: Rect) -> (Rect, Rect) {
    let dim = Style::default().fg(Color::Rgb(150, 150, 150));
    let split = |r: Rect| -> (Rect, Rect) {
        let w = LABEL_COLS.min(r.width);
        (Rect { width: w, ..r }, Rect { x: r.x + w, width: r.width - w, ..r })
    };
    let (tl, tt) = split(tools);
    let (gl, gt) = split(guides);
    frame.render_widget(Paragraph::new("Tools ▸").style(dim), tl);
    frame.render_widget(Paragraph::new("Guides ▸").style(dim), gl);
    (tt, gt)
}

const VIDEO_TOOLS: [&str; 6] = [
    "Convert: change a video's container or format, e.g. MKV to MP4.",
    "Compress: shrink the file size, trading some picture quality.",
    "Trim: keep only the part between a start and an end time.",
    "Merge: join several videos into one, in order.",
    "Extraction: save frames from a stretch of the video as pictures.",
    "Resize: change the video's width and height.",
];
const AUDIO_TOOLS: [&str; 6] = [
    "Convert: change an audio file's format, e.g. WAV to MP3.",
    "Extract: pull the sound track out of a video file.",
    "Trim: keep only the part between a start and an end time.",
    "Speed: play faster or slower, with or without changing pitch.",
    "Fade: ease the sound in at the start or out at the end.",
    "Volume: make the whole file quieter or louder.",
];
const IMAGE_TOOLS: [&str; 6] = [
    "Convert: change a picture's format, e.g. PNG to JPG.",
    "Resize: change the picture's width and height.",
    "Compress: shrink the file size, trading some detail.",
    "Crop: cut out a rectangle and keep only that.",
    "Rotate: turn by quarter turns, or mirror / flip it.",
    "Filter: apply a visual effect such as invert.",
];

/// Describes the highlighted tab. Shown in the empty band under the tab rows, which
/// is blank until a screen is opened.
pub fn render_tab_description(frame: &mut Frame<'_>, area: Rect, set: TabSet, row: usize, col: usize) {
    let tools = match set { TabSet::Video => &VIDEO_TOOLS, TabSet::Audio => &AUDIO_TOOLS, TabSet::Image => &IMAGE_TOOLS };
    let col = col.min(5);
    let text = if row == 0 {
        format!("{}  Press ENTER to open it.", tools[col])
    } else {
        let name = tools[col].split(':').next().unwrap_or("this tool");
        format!("{name} Guide: explains every option and what it does to your file. Press ENTER to read it.")
    };
    frame.render_widget(
        Paragraph::new(text).alignment(Alignment::Center).style(Style::default().fg(Color::Rgb(200, 160, 255))),
        Rect { height: 1, ..area },
    );
}

pub fn render_home_description(frame: &mut Frame<'_>, area: Rect, selected: usize) {
    let text = match selected {
        0 => "Image: convert, resize, compress, crop, rotate and filter pictures.",
        1 => "Video: convert, compress, trim, merge, extract frames and resize.",
        _ => "Audio: convert, extract from video, trim, change speed, fade and volume.",
    };
    frame.render_widget(
        Paragraph::new(text).alignment(Alignment::Center).style(Style::default().fg(Color::Rgb(200, 160, 255))),
        Rect { height: 1, ..area },
    );
}
