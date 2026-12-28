//! Design tokens. Colours were measured from the reference look (dark slate chrome, near-black
//! navy model space) and are SnipeCAD's own values; every widget reads them from here.
//!
//! Two palettes: [`Tokens::DARK`] (the original look) and [`Tokens::LIGHT`]. The interface theme
//! changes the chrome (title and tool bar, menus, palettes, tabs, command line, status bar,
//! dialogs); the drawing area keeps its model-space colours in both, as drawing colours are not
//! part of the interface theme. [`Tokens::get`] returns the palette of the theme in use, which
//! [`CadApp::logic`](crate::CadApp::logic) resolves once per frame from the user's [`ThemePref`].

use std::cell::Cell;

use egui::{Color32, FontFamily, FontId, Theme, Visuals};
use serde::{Deserialize, Serialize};

/// The interface theme the user chose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemePref {
    /// Follow the operating system's light/dark appearance, live.
    System,
    Light,
    /// The default: SnipeCAD's original look.
    #[default]
    Dark,
}

/// The theme `System` uses when the OS (or browser) reports no appearance.
pub const SYSTEM_FALLBACK: Theme = Theme::Dark;

impl ThemePref {
    pub const ALL: [ThemePref; 3] = [ThemePref::System, ThemePref::Light, ThemePref::Dark];

    pub fn as_str(self) -> &'static str {
        match self {
            ThemePref::System => "system",
            ThemePref::Light => "light",
            ThemePref::Dark => "dark",
        }
    }

    pub fn parse(s: &str) -> Option<ThemePref> {
        ThemePref::ALL.into_iter().find(|t| t.as_str().eq_ignore_ascii_case(s.trim()))
    }

    /// The theme to show, given what the OS reports (`ctx.system_theme()`).
    pub fn resolve(self, system: Option<Theme>) -> Theme {
        match self {
            ThemePref::System => system.unwrap_or(SYSTEM_FALLBACK),
            ThemePref::Light => Theme::Light,
            ThemePref::Dark => Theme::Dark,
        }
    }
}

thread_local! {
    /// The theme in use on the UI thread (set by [`set_active`] each frame).
    static ACTIVE: Cell<Theme> = const { Cell::new(Theme::Dark) };
}

/// The theme [`Tokens::get`] returns colours for.
pub fn active() -> Theme {
    ACTIVE.with(Cell::get)
}

pub fn set_active(theme: Theme) {
    ACTIVE.with(|a| a.set(theme));
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub chrome: Color32,
    pub chrome_dark: Color32,
    pub panel: Color32,
    pub tab_active: Color32,
    pub control: Color32,
    pub control_hover: Color32,
    pub border: Color32,
    pub canvas: Color32,
    pub grid_minor: Color32,
    pub grid_major: Color32,
    pub axis_x: Color32,
    pub axis_y: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_faint: Color32,
    pub icon: Color32,
    pub icon_accent: Color32,
    pub icon_point: Color32,
    pub accent: Color32,
    pub selection: Color32,
    /// A selected annotative object at its other scales (SELECTIONANNODISPLAY): the selection
    /// colour, faded.
    pub selection_faded: Color32,
    pub hover: Color32,
    pub grip: Color32,
    pub grip_hot: Color32,
    /// Grips of dynamic block references (AutoCAD's GRIPDYNCOLOR).
    pub grip_dyn: Color32,
    pub snap: Color32,
    /// COMPARE: objects only in this drawing, only in the other one, and the areas of change.
    pub compare_this: Color32,
    pub compare_other: Color32,
    pub compare_area: Color32,
    pub window_stroke: Color32,
    pub crossing_stroke: Color32,
    pub cmd_bg: Color32,
    pub toggle_on: Color32,
    /// Text fields and other inset (extreme) backgrounds.
    pub field: Color32,
    /// Selected text and selected list rows.
    pub select_bg: Color32,
    /// Lines and labels drawn straight onto the drawing area (UCS icon, viewport label, rubber
    /// bands): they follow the model-space background, not the interface theme.
    pub canvas_ink: Color32,
    /// The command-line history lines behind the input bar.
    pub cmd_history: Color32,
    pub cmd_border: Color32,
    /// Command-line keywords (`[Undo/Close]`) and their hover background.
    pub cmd_keyword: Color32,
    pub cmd_keyword_hover: Color32,
    /// The command-line AutoComplete list: background and the highlighted first row.
    pub list_bg: Color32,
    pub list_row: Color32,
    /// Transient warnings (status bar messages).
    pub warn: Color32,
    /// The drawing-area crosshair cursor and its pick box.
    pub crosshair: Color32,
    /// The sheet of paper on a layout tab.
    pub paper: Color32,
}

impl Tokens {
    pub const DARK: Tokens = Tokens {
        chrome: Color32::from_rgb(0x3b, 0x44, 0x53),
        chrome_dark: Color32::from_rgb(0x31, 0x38, 0x44),
        panel: Color32::from_rgb(0x3c, 0x44, 0x52),
        tab_active: Color32::from_rgb(0x4e, 0x5a, 0x6e),
        control: Color32::from_rgb(0x50, 0x5a, 0x6d),
        control_hover: Color32::from_rgb(0x5c, 0x67, 0x7c),
        border: Color32::from_rgb(0x23, 0x29, 0x30),
        canvas: Color32::from_rgb(0x22, 0x28, 0x2f),
        grid_minor: Color32::from_rgb(0x29, 0x30, 0x3a),
        grid_major: Color32::from_rgb(0x31, 0x39, 0x45),
        axis_x: Color32::from_rgb(0x56, 0x28, 0x29),
        axis_y: Color32::from_rgb(0x28, 0x4a, 0x2e),
        text: Color32::from_rgb(0xd7, 0xdb, 0xe0),
        text_dim: Color32::from_rgb(0xbc, 0xc3, 0xcc),
        text_faint: Color32::from_rgb(0xad, 0xb4, 0xbe),
        icon: Color32::from_rgb(0xcf, 0xd4, 0xdb),
        icon_accent: Color32::from_rgb(0x4f, 0xa3, 0xf7),
        icon_point: Color32::from_rgb(0xf0, 0x7a, 0x3a),
        accent: Color32::from_rgb(0x3d, 0x8b, 0xfd),
        selection: Color32::from_rgb(0x4a, 0x8f, 0xff),
        selection_faded: Color32::from_rgba_premultiplied(0x21, 0x40, 0x72, 0x73),
        hover: Color32::from_rgb(0x9c, 0xc6, 0xff),
        grip: Color32::from_rgb(0x2f, 0x6b, 0xff),
        grip_hot: Color32::from_rgb(0xff, 0x3b, 0x3b),
        grip_dyn: Color32::from_rgb(0x26, 0xc6, 0xe8),
        snap: Color32::from_rgb(0x2f, 0xd0, 0x62),
        compare_this: Color32::from_rgb(0x4c, 0xd9, 0x7b),
        compare_other: Color32::from_rgb(0xff, 0x5c, 0x5c),
        compare_area: Color32::from_rgb(0xff, 0xb4, 0x3c),
        window_stroke: Color32::from_rgb(0x6f, 0xa8, 0xff),
        crossing_stroke: Color32::from_rgb(0x7f, 0xe0, 0x7f),
        cmd_bg: Color32::from_rgba_premultiplied(0x34, 0x3c, 0x4a, 0xf0),
        toggle_on: Color32::from_rgb(0x3d, 0x8b, 0xfd),
        field: Color32::from_rgb(0x31, 0x38, 0x44),
        select_bg: Color32::from_rgb(0x3d, 0x8b, 0xfd),
        canvas_ink: Color32::from_rgb(0xa3, 0xaa, 0xb4),
        cmd_history: Color32::from_rgba_unmultiplied_const(0x2a, 0x30, 0x3a, 170),
        cmd_border: Color32::from_rgb(0x55, 0x5f, 0x70),
        cmd_keyword: Color32::from_rgb(0x8f, 0xc1, 0xff),
        cmd_keyword_hover: Color32::from_rgb(0x2f, 0x5e, 0xa8),
        list_bg: Color32::from_rgb(0x2b, 0x31, 0x3b),
        list_row: Color32::from_rgb(0x3a, 0x42, 0x50),
        warn: Color32::from_rgb(0xff, 0xd0, 0x80),
        crosshair: Color32::from_rgb(0xe8, 0xe8, 0xe8),
        paper: Color32::WHITE,
    };

    /// Light grey chrome with dark text. The drawing-area colours (canvas, grid, axes, selection,
    /// grips, snap markers, selection windows) are the same as [`Tokens::DARK`]'s.
    pub const LIGHT: Tokens = Tokens {
        chrome: Color32::from_rgb(0xe4, 0xe7, 0xeb),
        chrome_dark: Color32::from_rgb(0xd5, 0xd9, 0xdf),
        panel: Color32::from_rgb(0xee, 0xf0, 0xf3),
        tab_active: Color32::from_rgb(0xc8, 0xd3, 0xe2),
        control: Color32::from_rgb(0xdc, 0xe0, 0xe6),
        control_hover: Color32::from_rgb(0xcb, 0xd2, 0xdc),
        border: Color32::from_rgb(0xb3, 0xba, 0xc4),
        text: Color32::from_rgb(0x1d, 0x23, 0x2b),
        text_dim: Color32::from_rgb(0x47, 0x50, 0x5c),
        text_faint: Color32::from_rgb(0x62, 0x6a, 0x76),
        icon: Color32::from_rgb(0x34, 0x3c, 0x48),
        icon_accent: Color32::from_rgb(0x1b, 0x6f, 0xd6),
        icon_point: Color32::from_rgb(0xd3, 0x5a, 0x1c),
        accent: Color32::from_rgb(0x2f, 0x7c, 0xf6),
        cmd_bg: Color32::from_rgba_unmultiplied_const(0xf9, 0xfa, 0xfb, 0xf0),
        toggle_on: Color32::from_rgb(0x2f, 0x7c, 0xf6),
        field: Color32::from_rgb(0xff, 0xff, 0xff),
        select_bg: Color32::from_rgb(0xb6, 0xd3, 0xfb),
        cmd_history: Color32::from_rgba_unmultiplied_const(0xf0, 0xf2, 0xf5, 0xdc),
        cmd_border: Color32::from_rgb(0xa9, 0xb0, 0xba),
        cmd_keyword: Color32::from_rgb(0x15, 0x59, 0xc0),
        cmd_keyword_hover: Color32::from_rgb(0xcf, 0xe0, 0xfa),
        list_bg: Color32::from_rgb(0xfb, 0xfc, 0xfd),
        list_row: Color32::from_rgb(0xe3, 0xe8, 0xef),
        warn: Color32::from_rgb(0x8a, 0x53, 0x00),
        ..Tokens::DARK
    };

    /// The palette of `theme`.
    pub fn of(theme: Theme) -> Tokens {
        match theme {
            Theme::Dark => Tokens::DARK,
            Theme::Light => Tokens::LIGHT,
        }
    }

    /// The palette of the theme in use, with the user's drawing-area colours ([`set_canvas`]).
    pub fn get() -> Tokens {
        CANVAS.with(Cell::get).over(Tokens::of(active()))
    }

    /// A fainter `canvas_ink` for graphics aids on the drawing area (extension lines, the unit
    /// circle of SCALE's reLative option): it follows the model background like `canvas_ink`
    /// does, which `text_dim` and `text_faint` (colours for text on panels) do not.
    pub fn canvas_ink_faint(&self) -> Color32 {
        mix(self.canvas, self.canvas_ink, 0.8)
    }

    /// The ink and the fainter ink for graphics aids drawn over `surface`: the model background,
    /// or the sheet on a layout tab (as the crosshair takes its ink from the surface under it).
    pub fn aids_over(&self, surface: Color32) -> (Color32, Color32) {
        let t = self.with_model_background(surface);
        (t.canvas_ink, t.canvas_ink_faint())
    }

    /// The ink and the fainter ink for graphics aids over the grey surround of a layout tab's
    /// sheet ([`SHEET_SURROUND`], the same in both themes). The sheet's dark ink is 1.1:1 on it and
    /// the usual light ink gives the fainter one only 2.5:1, so these are white and a mix of it.
    pub fn aids_over_sheet_surround() -> (Color32, Color32) {
        (Color32::WHITE, mix(SHEET_SURROUND, Color32::WHITE, 0.75))
    }

    /// These tokens with `bg` as the model-space background: the grid, axes, crosshair and the
    /// lines drawn on the drawing area are recomputed to stay visible on it.
    pub fn with_model_background(self, bg: Color32) -> Tokens {
        let light = luminance(bg) > 0.5;
        let ink = if light { Color32::BLACK } else { Color32::WHITE };
        Tokens {
            canvas: bg,
            grid_minor: mix(bg, ink, 0.05),
            grid_major: mix(bg, ink, 0.11),
            axis_x: mix(bg, Color32::from_rgb(0xd0, 0x30, 0x30), 0.3),
            axis_y: mix(bg, Color32::from_rgb(0x30, 0xb0, 0x40), 0.3),
            canvas_ink: if light { Color32::from_rgb(0x47, 0x50, 0x5c) } else { Tokens::DARK.canvas_ink },
            crosshair: crosshair_color(bg),
            ..self
        }
    }
}

/// The grey a layout tab paints around its sheet.
pub(crate) const SHEET_SURROUND: Color32 = Color32::from_rgb(0x50, 0x57, 0x63);

/// The thin crosshair and pickbox contrast with the surface under their centre.
pub(crate) fn crosshair_color(background: Color32) -> Color32 {
    if luminance(background) > 0.5 { Color32::from_rgb(0x20, 0x20, 0x20) } else { Tokens::DARK.crosshair }
}

/// The user's drawing-area preferences (Options ▸ Display and Drafting); `None` keeps the theme's
/// colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Canvas {
    pub model: Option<Color32>,
    pub paper: Option<Color32>,
    /// The side of an object snap marker, in points.
    pub snap_marker: f32,
    /// The colour selected objects are highlighted in.
    pub selection: Option<Color32>,
}

/// How opaque [`Tokens::selection_faded`] is next to the selection colour.
const SELECTION_FADE: f32 = 0.45;

/// The default object snap marker size.
pub const SNAP_MARKER: f32 = 11.0;

impl Default for Canvas {
    fn default() -> Self {
        Canvas { model: None, paper: None, snap_marker: SNAP_MARKER, selection: None }
    }
}

impl Canvas {
    fn over(self, t: Tokens) -> Tokens {
        let t = match self.model {
            Some(bg) => t.with_model_background(bg),
            None => t,
        };
        let (selection, selection_faded) = match self.selection {
            Some(c) => (c, c.gamma_multiply(SELECTION_FADE)),
            None => (t.selection, t.selection_faded),
        };
        Tokens { paper: self.paper.unwrap_or(t.paper), selection, selection_faded, ..t }
    }
}

thread_local! {
    /// The drawing-area preferences in use on the UI thread (set by [`set_canvas`] each frame).
    static CANVAS: Cell<Canvas> = Cell::new(Canvas::default());
}

pub fn set_canvas(c: Canvas) {
    CANVAS.with(|v| v.set(c));
}

/// Half the side of an object snap marker, in points.
pub fn snap_marker_half() -> f32 {
    CANVAS.with(Cell::get).snap_marker / 2.0
}

/// Relative luminance of `c` (0 black … 1 white).
pub fn luminance(c: Color32) -> f32 {
    (0.299 * f32::from(c.r()) + 0.587 * f32::from(c.g()) + 0.114 * f32::from(c.b())) / 255.0
}

/// `a` moved the fraction `f` towards `b`.
fn mix(a: Color32, b: Color32, f: f32) -> Color32 {
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * f).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

pub fn small() -> FontId {
    FontId::new(11.5, FontFamily::Proportional)
}
pub fn body() -> FontId {
    FontId::new(12.5, FontFamily::Proportional)
}
pub fn mono() -> FontId {
    FontId::new(12.0, FontFamily::Monospace)
}

/// Builds the interface font configuration using [`craft_ui::fonts::UiFonts`]: embeds any faces
/// from `snipecad_fonts::CRAFT_FONTS`. Scripts no installed face covers (CJK, Arabic, Hebrew, Thai,
/// Hangul, and all Indic scripts: `Deva`, `Beng`, `Guru`, `Gujr`, `Orya`, `Taml`, `Telu`, `Knda`,
/// `Mlym`, `Sinh`) are resolved on demand from installed system fonts by [`install_fonts`], which
/// installs the [`OnDemandFonts`](craft_ui::fonts::OnDemandFonts) loader itself because it
/// builds the stack by hand ([`build_font_stack`]).
pub fn ui_fonts() -> craft_ui::fonts::UiFonts<'static> {
    static I18N_SCRIPTS: craft_ui::fonts::I18nScripts = craft_ui::fonts::I18nScripts;
    craft_ui::fonts::UiFonts::new(&I18N_SCRIPTS).craft_faces(craft_embedded_faces())
}

/// The fonts [`install_fonts`] installs for `language`.
fn language_fonts(language: &str) -> egui::FontDefinitions {
    #[cfg(test)]
    LANGUAGE_FONT_READS.with(|n| n.set(n.get() + 1));
    let mut fonts = egui::FontDefinitions::default();
    let mut added: Vec<(String, std::sync::Arc<egui::FontData>)> = Vec::new();
    #[cfg(not(target_arch = "wasm32"))]
    let chinese = language.starts_with("zh");
    #[cfg(not(target_arch = "wasm32"))]
    {
        for path in installed(system_ui_candidates()) {
            // A Vietnamese interface takes the first one with its letters.
            if language == "vi" && vietnamese_font() != Some(path.as_path()) {
                continue;
            }
            if let Some(bytes) = read_capped(&path, MAX_UI_FONT_BYTES) {
                fonts.font_data.insert("system-ui".into(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
                if let Some(f) = fonts.families.get_mut(&FontFamily::Proportional) {
                    f.insert(0, "system-ui".into());
                }
                // Keep Hack first in Monospace, then use the system face for glyphs Hack lacks.
                if let Some(f) = fonts.families.get_mut(&FontFamily::Monospace) {
                    let at = f.iter().position(|name| name == "Hack").map_or(0, |i| i + 1);
                    f.insert(at, "system-ui".into());
                }
                break;
            }
        }
        let mut paths: Vec<&std::path::Path> = Vec::new();
        if !chinese {
            paths.extend(japanese_font());
        }
        paths.extend(cjk_font());
        paths.dedup();
        added.extend(
            paths
                .into_iter()
                .filter_map(|p| read_capped(p, MAX_UI_FONT_BYTES))
                .enumerate()
                .map(|(i, bytes)| (format!("system-cjk-{i}"), std::sync::Arc::new(egui::FontData::from_owned(bytes)))),
        );
        // العربية: an installed Arabic face after the Latin ones (egui's bundled faces carry no
        // Arabic glyphs), for the Arabic interface.
        if language == "ar"
            && let Some(bytes) = arabic_font().and_then(|p| read_capped(p, MAX_UI_FONT_BYTES))
        {
            added.push(("system-arabic".into(), std::sync::Arc::new(egui::FontData::from_owned(bytes))));
        }
        // עברית: an installed Hebrew face after the Latin ones (egui's bundled faces carry no
        // Hebrew glyphs), loaded in every interface so the language picker can show עברית.
        if let Some(face) = hebrew_font() {
            let mut data = egui::FontData::from_owned(face.bytes.as_ref().clone());
            data.index = face.index;
            added.push(("system-hebrew".into(), std::sync::Arc::new(data)));
        }
        // தமிழ்: likewise an installed Tamil face, for the Tamil interface.
        if language == "ta"
            && let Some(bytes) = tamil_font().and_then(|p| read_capped(p, MAX_UI_FONT_BYTES))
        {
            added.push(("system-tamil".into(), std::sync::Arc::new(egui::FontData::from_owned(bytes))));
        }
    }
    let embedded: Vec<_> = snipecad_fonts::CRAFT_FONTS.iter().collect();
    added.extend(
        embedded_ui_faces(&embedded, language)
            .into_iter()
            .map(|f| (format!("craft-{}", f.stem()), std::sync::Arc::new(egui::FontData::from_static(f.bytes)))),
    );
    // Korean: Noto Sans CJK and most CJK fonts above already cover Hangul; else a Hangul font.
    if language == "ko"
        && !cjk_covers_hangul()
        && let Some(face) = korean_font()
    {
        let mut data = egui::FontData::from_owned(face.bytes.as_ref().clone());
        data.index = face.index;
        added.push(("korean-ui".into(), std::sync::Arc::new(data)));
    }
    for (name, data) in added {
        fonts.font_data.insert(name.clone(), data);
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            if let Some(f) = fonts.families.get_mut(&family) {
                f.push(name.clone());
            }
        }
    }
    // `default_fonts` supplies Ubuntu-Light (Proportional) and Hack (Monospace). Hack also
    // carries the modifier symbols (⇧) that proportional shortcut labels use; keep it as a
    // bounded late fallback when Ubuntu-Light lacks one. The monochrome emoji face (enabled by
    // `monochrome_emoji_fonts`) supplies ⌘ in both families.
    if fonts.font_data.contains_key("Hack")
        && let Some(f) = fonts.families.get_mut(&FontFamily::Proportional)
        && !f.iter().any(|name| name == "Hack")
    {
        f.push("Hack".into());
    }
    fonts
}

#[cfg(target_arch = "wasm32")]
static WEB_FONT_FETCHER: std::sync::OnceLock<std::sync::Arc<dyn craft_ui::fonts::FontFetcher>> = std::sync::OnceLock::new();

impl Scripts {
    pub const NONE: Scripts = Scripts(0);
    pub const HANGUL: Scripts = Scripts(1);
    pub const THAI: Scripts = Scripts(1 << 1);
    pub const DEVANAGARI: Scripts = Scripts(1 << 2);
    pub const ARABIC: Scripts = Scripts(1 << 3);
    pub const HEBREW: Scripts = Scripts(1 << 4);
    /// Each script with a character a font must have to show it.
    #[cfg(not(target_arch = "wasm32"))]
    const SAMPLES: [(Scripts, char); 5] =
        [(Scripts::HANGUL, '한'), (Scripts::THAI, 'ก'), (Scripts::DEVANAGARI, 'क'), (Scripts::ARABIC, 'ع'), (Scripts::HEBREW, 'א')];

    /// The script of `c`, if it is one of these.
    pub fn of_char(c: char) -> Scripts {
        match u32::from(c) {
            0x0590..=0x05FF | 0xFB1D..=0xFB4F => Scripts::HEBREW,
            // The Arabic blocks only: not the intervening Syriac, Thaana, NKo, Samaritan or Mandaic blocks, and
            // not U+FEFF (the byte order mark, which can lead any name).
            0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFE => Scripts::ARABIC,
            0x0900..=0x097F | 0xA8E0..=0xA8FF => Scripts::DEVANAGARI,
            0x0E00..=0x0E7F => Scripts::THAI,
            0x1100..=0x11FF | 0x3130..=0x318F | 0xA960..=0xA97F | 0xAC00..=0xD7FF => Scripts::HANGUL,
            _ => Scripts::NONE,
        }
    }

    /// The scripts of `text`'s characters.
    pub fn of(text: &str) -> Scripts {
        text.chars().fold(Scripts::NONE, |s, c| s | Scripts::of_char(c))
    }

    pub fn contains(self, other: Scripts) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn without(self, other: Scripts) -> Scripts {
        Scripts(self.0 & !other.0)
    }
}

impl std::ops::BitOr for Scripts {
    type Output = Scripts;
    fn bitor(self, rhs: Scripts) -> Scripts {
        Scripts(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for Scripts {
    fn bitor_assign(&mut self, rhs: Scripts) {
        self.0 |= rhs.0;
    }
}

/// Faces read for names' scripts. They stay for the process, so showing a script again never
/// re-reads a file, and egui shares these `Arc`s on every install instead of copying the bytes.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
struct NameFonts {
    faces: Vec<std::sync::Arc<egui::FontData>>,
    /// The interface font `resolved` was worked out against: whether the UI font has a script
    /// depends on it, so a new one (another interface language) starts the answers over.
    primary: Option<std::sync::Arc<egui::FontData>>,
    /// Scripts looked for, with the face that shows them (`None`: the UI font has them).
    resolved: Vec<(Scripts, Option<usize>)>,
    /// Scripts no installed font showed, with the font table's [`snipecad_fonts::ttf::generation`]
    /// when that was found out. They are looked for again once the table changes (the user changed
    /// the font folders), not on a timer.
    unfound: Vec<(Scripts, u64)>,
    /// Scripts being looked for off the UI thread.
    loading: Scripts,
}

#[cfg(not(target_arch = "wasm32"))]
fn same_primary(a: &Option<std::sync::Arc<egui::FontData>>, b: &Option<std::sync::Arc<egui::FontData>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => std::sync::Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl NameFonts {
    /// Forget the misses found out against an older font table, so they are searched again.
    fn drop_stale_unfound(&mut self, generation: u64) {
        self.unfound.retain(|(_, g)| *g == generation);
    }

    /// Forget what was worked out against another interface font.
    fn use_primary(&mut self, primary: &Option<std::sync::Arc<egui::FontData>>) {
        if !same_primary(&self.primary, primary) {
            self.primary = primary.clone();
            self.resolved.clear();
            self.unfound.clear();
            self.faces.clear();
        }
    }

    /// Return cached faces and reserve pending lookups before the cache is unlocked.
    fn plan_lookup(
        &mut self,
        needed: Scripts,
        primary: &Option<std::sync::Arc<egui::FontData>>,
        generation: u64,
    ) -> (Vec<(String, std::sync::Arc<egui::FontData>)>, Scripts) {
        self.use_primary(primary);
        self.drop_stale_unfound(generation);
        let (mut shown, mut missing) = (Vec::new(), Scripts::NONE);
        for (s, _) in Scripts::SAMPLES {
            if !needed.contains(s) {
                continue;
            }
            match self.resolved.iter().find(|(k, _)| *k == s) {
                Some((_, Some(i))) if !shown.contains(i) => shown.push(*i),
                Some(_) => {}
                None if self.unfound.iter().any(|(k, _)| *k == s) => {}
                None => missing |= s,
            }
        }
        let out = shown.into_iter().filter_map(|i| Some((format!("names-fallback-{i}"), self.faces.get(i)?.clone()))).collect();
        let missing = missing.without(self.loading);
        self.loading |= missing;
        (out, missing)
    }
}

/// Clears a search's scripts from `loading` when it ends, also when the loader panics, so they are
/// looked for again instead of staying "loading" for good.
#[cfg(not(target_arch = "wasm32"))]
struct LoadingGuard(Scripts, Option<egui::Context>);

#[cfg(not(target_arch = "wasm32"))]
impl Drop for LoadingGuard {
    fn drop(&mut self) {
        let mut c = name_fonts();
        c.loading = c.loading.without(self.0);
        drop(c);
        NAME_FONTS_LOADED.fetch_add(1, std::sync::atomic::Ordering::Release);
        if let Some(ctx) = &self.1 {
            ctx.request_repaint();
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn name_fonts() -> std::sync::MutexGuard<'static, NameFonts> {
    static CACHE: std::sync::OnceLock<std::sync::Mutex<NameFonts>> = std::sync::OnceLock::new();
    CACHE.get_or_init(Default::default).lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Bumped each time faces for names finish loading off the UI thread, so the caller installs the
/// fonts again to show them.
static NAME_FONTS_LOADED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Changes when faces for names' scripts finished loading since they were asked for.
pub fn fonts_generation() -> u64 {
    // The font table's change count is part of it: a changed table makes the caller look again
    // for scripts no font showed.
    NAME_FONTS_LOADED.load(std::sync::atomic::Ordering::Acquire).wrapping_add(snipecad_fonts::ttf::generation())
}

/// [`install_fonts`], then a face for each of `names`' scripts the interface language's fonts
/// don't cover (a Korean layer name in an English interface; a Thai, Devanagari, Arabic or Hebrew
/// drawing name), found the way drawing text finds one ([`snipecad_fonts::ttf::fallback_for`]).
/// Faces not read yet are looked for off the UI thread; [`fonts_generation`] changes when they
/// are ready, and installing again shows them.
pub fn install_fonts_for(ctx: &egui::Context, language: &str, names: Scripts) {
    crate::mtext_editor::install_diameter_glyph(ctx);
    #[cfg_attr(target_arch = "wasm32", allow(unused_mut))]
    let mut fonts = cached_language_fonts(language);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let primary = fonts.font_data.get("system-ui").cloned();
        for (name, data) in name_faces(ctx, language, names, primary) {
            fonts.font_data.insert(name.clone(), data);
            for family in [FontFamily::Proportional, FontFamily::Monospace] {
                if let Some(f) = fonts.families.get_mut(&family) {
                    f.push(name.clone());
                }
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    let _ = names;
    craft_ui::fonts::load(ctx, fonts);
}

/// [`language_fonts`] for `language`, read once: installing again for another name's script or
/// when faces finish loading reuses them (a clone shares their `Arc`s) instead of reading the UI
/// and CJK font files on the UI thread again. Only the last language is kept, so trying several
/// interface languages doesn't keep a copy of the large font files for each. Fonts are installed
/// on the UI thread, so the entry is that thread's.
fn cached_language_fonts(language: &str) -> egui::FontDefinitions {
    thread_local! {
        static READ: std::cell::RefCell<Option<(String, egui::FontDefinitions)>> = const { std::cell::RefCell::new(None) };
    }
    READ.with_borrow_mut(|read| match read {
        Some((l, fonts)) if l == language => fonts.clone(),
        _ => {
            let fonts = language_fonts(language);
            *read = Some((language.to_string(), fonts.clone()));
            fonts
        }
    })
}

#[cfg(any(target_arch = "wasm32", test))]
fn web_ui_fonts<'a>(
    language: &str,
    served: &'a [craft_fonts_build::ServedFace],
    fetcher: Option<std::sync::Arc<dyn craft_ui::fonts::FontFetcher>>,
) -> craft_ui::fonts::UiFonts<'a> {
    let fonts = craft_ui::fonts::UiFonts::new(&craft_ui::fonts::I18nScripts)
        .craft_faces(craft_embedded_faces())
        .on_demand(std::sync::Arc::new(craft_ui::fonts::NoCandidates))
        .served_faces(served)
        .family(craft_ui::fonts::Family::monospace())
        .ui_language(language);
    match fetcher {
        Some(fetcher) => fonts.fetcher(fetcher),
        None => fonts,
    }
    if language == "ar" {
        needed = needed.without(Scripts::ARABIC);
    }
    let mut c = name_fonts();
    let (out, missing) = c.plan_lookup(needed, &primary, snipecad_fonts::ttf::generation());
    drop(c);
    if !missing.is_empty() {
        let worker_ctx = ctx.clone();
        let spawned = std::thread::Builder::new().name("ui-fonts".into()).spawn(move || {
            let _loading = LoadingGuard(missing, Some(worker_ctx));
            load_name_faces(missing, primary);
        });
        if let Err(e) = spawned {
            log::warn!("interface fonts for other scripts not loaded: {e}");
            let mut c = name_fonts();
            c.loading = c.loading.without(missing);
            drop(c);
            NAME_FONTS_LOADED.fetch_add(1, std::sync::atomic::Ordering::Release);
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }
    }
    out
}
/// Builds the font stack with the system UI face first in Proportional when available.
/// Monospace keeps Hack first, followed by the same system face.
fn build_font_stack(language: &str) -> craft_ui::fonts::Stack {
    #[cfg(target_arch = "wasm32")]
    let mut stack = web_ui_fonts(language, snipecad_fonts::SERVED_FONTS, WEB_FONT_FETCHER.get().cloned()).stack();
    #[cfg(not(target_arch = "wasm32"))]
    let mut stack = ui_fonts().ui_language(language).stack();
    let defaults = craft_ui::fonts::deflated_default_definitions();
    let proportional = craft_ui::fonts::FontRef::proportional();
    let monospace = craft_ui::fonts::FontRef::monospace();

/// Look for faces for `missing` (off the UI thread) and record them in the cache. `primary` is the
/// interface font the search is for; if the interface changed meanwhile the answers are dropped.
#[cfg(not(target_arch = "wasm32"))]
fn load_name_faces(missing: Scripts, primary: Option<std::sync::Arc<egui::FontData>>) {
    use snipecad_fonts::ttf::{Face, fallback_for};
    let generation = snipecad_fonts::ttf::generation();
    let face_of_primary = primary.as_deref().and_then(|d| Face::new(std::sync::Arc::new(d.bytes().to_vec()), d.index));
    // For each script: `Ok(None)` the UI font has it, `Ok(Some)` a face that does, `Err` none does.
    let mut found: Vec<(Scripts, Result<Option<Face>, ()>)> = Vec::new();
    for (s, sample) in Scripts::SAMPLES {
        if !missing.contains(s) {
            continue;
        }
        let face = if face_of_primary.as_ref().is_some_and(|p| p.has_glyph(sample)) || (s == Scripts::HANGUL && cjk_covers_hangul()) {
            Ok(None)
        } else if let Some(f) = found.iter().filter_map(|(_, f)| f.as_ref().ok()?.as_ref()).find(|f| f.has_glyph(sample)) {
            Ok(Some(f.clone()))
        } else {
            fallback_for(sample).map(Some).ok_or(())
        };
        found.push((s, face));
    }
    if let Some(inter) = defaults.font_data.get("Inter-Regular") {
        stack.insert(&monospace, usize::MAX, "Inter-Regular", (**inter).clone());
    }
    // Noto Emoji carries the pictographs `icons.rs` draws as text (✳, ❄) that the interface faces
    // lack; emoji-icon-font adds the few it doesn't have.
    for (name, emoji) in [("NotoEmoji-Regular", craft_ui::fonts::noto_emoji()), ("emoji-icon-font", craft_ui::fonts::emoji_icon_font())] {
        if let Some(emoji) = emoji {
            for family in [&proportional, &monospace] {
                stack.insert(family, usize::MAX, name, emoji.clone());
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(data) = system_ui_font(language) {
            let mono_at = stack.chain(&monospace).iter().position(|n| n == "Hack").map_or(0, |i| i + 1);
            stack.insert(&proportional, 0, "system-ui", data.clone());
            stack.insert(&monospace, mono_at, "system-ui", data);
        }
        // Use the same Arabic face as the language picker, including faces SystemCandidates misses.
        if language == "ar"
            && let Some(data) = arabic_font().and_then(cached_font_data)
        {
            for family in [&proportional, &monospace] {
                stack.insert(family, usize::MAX, "system-arabic", data.clone());
            }
        }
        // Install the validated Tamil face for `"ta"` so `can_show("ta")` and `install_fonts`
        // agree even when the only installed Tamil font (e.g. Samyak-Tamil) is not in
        // `SystemCandidates`.
        if language == "ta"
            && let Some(data) = tamil_font().and_then(cached_font_data)
        {
            for family in [&proportional, &monospace] {
                stack.insert(family, usize::MAX, "system-tamil", data.clone());
            }
        }
        // The validated Bangla face, for the same reason.
        if language == "bn"
            && let Some(data) = bangla_font().and_then(cached_font_data)
        {
            for family in [&proportional, &monospace] {
                stack.insert(family, usize::MAX, "system-bangla", data.clone());
            }
        }
        // The validated Thai face, for the same reason. Thai names in other interfaces come
        // from the on-demand loader.
        if language == "th"
            && let Some(data) = thai_font().and_then(cached_font_data)
        {
            for family in [&proportional, &monospace] {
                stack.insert(family, usize::MAX, "system-thai", data.clone());
            }
        }
        // Install the validated Hebrew face in every interface so `can_show("he")` and the
        // language picker agree even on macOS hosts where Raanana.ttc is the only Hebrew face.
        if let Some(face) = hebrew_font() {
            let data = egui::FontData::from_blob(face.bytes.clone(), face.index);
            for family in [&proportional, &monospace] {
                stack.insert(family, usize::MAX, "system-hebrew", data.clone());
            }
        }
    }
    // craft-ui draws titles, headings and strong text in its semibold family when the stack has
    // one. Give that family the finished Proportional chain, so those roles keep the interface
    // face and the system fallbacks added above.
    let semibold = craft_ui::fonts::FontRef::named(craft_ui::fonts::SEMIBOLD);
    let chain = stack.chain(&proportional).to_vec();
    for name in stack.chain(&semibold).to_vec() {
        if !chain.contains(&name) {
            stack.remove(&name);
        }
    }
    let faces = stack.flat_definitions();
    for (index, name) in chain.iter().enumerate() {
        if let Some(data) = faces.font_data.get(name) {
            stack.insert(&semibold, index, name, (**data).clone());
        }
    }
    stack
}

/// Installs the interface font stack for `language` onto `ctx`.
///
/// Uses [`ui_fonts`] for bundled and embedded fallbacks. Scripts missing from the installed stack,
/// including the Indic scripts `Deva`, `Beng`, `Guru`, `Gujr`, `Orya`, `Taml`, `Telu`, `Knda`,
/// `Mlym` and `Sinh`, load on demand from system fonts on native.
pub fn install_fonts(ctx: &egui::Context, language: &str) {
    crate::mtext_editor::install_diameter_glyph(ctx);
    build_font_stack(language).install(ctx);
    #[cfg(not(target_arch = "wasm32"))]
    let candidates: std::sync::Arc<dyn craft_ui::fonts::FontCandidates> = std::sync::Arc::new(craft_ui::fonts::SystemCandidates);
    #[cfg(target_arch = "wasm32")]
    let candidates: std::sync::Arc<dyn craft_ui::fonts::FontCandidates> = std::sync::Arc::new(craft_ui::fonts::NoCandidates);
    craft_ui::fonts::OnDemandFonts::new(candidates, craft_ui::fonts::han_for_locale(language, None)).install(ctx);
}

#[cfg(not(target_arch = "wasm32"))]
fn system_ui_font(language: &str) -> Option<egui::FontData> {
    if language == "vi" {
        vietnamese_font().and_then(cached_font_data)
    } else {
        installed(system_ui_candidates()).find_map(|path| cached_font_data(&path))
    }
}

/// The face data of the font file at `path`, read once: [`install_fonts`] runs on the UI thread at
/// every language or font-table change, and must not read the same font files again each time.
#[cfg(not(target_arch = "wasm32"))]
fn cached_font_data(path: &std::path::Path) -> Option<egui::FontData> {
    type Cache = std::collections::HashMap<std::path::PathBuf, Option<std::sync::Arc<Vec<u8>>>>;
    static READ: std::sync::Mutex<Option<Cache>> = std::sync::Mutex::new(None);
    let mut read = READ.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let bytes = read
        .get_or_insert_with(Cache::new)
        .entry(path.to_path_buf())
        .or_insert_with(|| read_capped(path, MAX_UI_FONT_BYTES).map(std::sync::Arc::new))
        .clone()?;
    Some(egui::FontData::from_blob(bytes, 0))
}

/// The system interface fonts [`install_fonts`] looks for, in order; it loads the first installed
/// one ahead of egui's bundled faces.
#[cfg(not(target_arch = "wasm32"))]
fn system_ui_candidates() -> &'static [&'static str] {
    if cfg!(target_os = "macos") {
        &["/System/Library/Fonts/SFNS.ttf", "/System/Library/Fonts/Helvetica.ttc", "/Library/Fonts/Arial.ttf"]
    } else if cfg!(windows) {
        &["C:\\Windows\\Fonts\\segoeui.ttf", "C:\\Windows\\Fonts\\arial.ttf"]
    } else {
        &[
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        ]
    }
}

/// The first of the `installed` interface fonts (see [`installed`]: the candidates' own paths,
/// then the same files found elsewhere) that, for the Vietnamese interface, has the Vietnamese
/// letters: the system interface font [`install_fonts`] loads ahead of egui's faces.
#[cfg(not(target_arch = "wasm32"))]
fn ui_font_choice(
    installed: impl IntoIterator<Item = std::path::PathBuf>,
    vietnamese: bool,
    has_vietnamese: impl Fn(&std::path::Path) -> bool,
) -> Option<std::path::PathBuf> {
    installed.into_iter().find(|p| !vietnamese || has_vietnamese(p))
}

/// Whether `face` has every letter Vietnamese adds to Latin: the tone-marked vowels of Latin
/// Extended Additional (U+1EA0–U+1EF9), and ơ, ư, đ.
#[cfg(not(target_arch = "wasm32"))]
fn covers_vietnamese(face: &snipecad_fonts::ttf::Face) -> bool {
    ('\u{1ea0}'..='\u{1ef9}').chain(['ơ', 'Ơ', 'ư', 'Ư', 'đ', 'Đ']).all(|c| face.has_glyph(c))
}

/// The system interface font the Vietnamese interface takes: the first installed one of
/// [`system_ui_candidates`] (where [`install_fonts`] looks, its usual path or elsewhere) whose first face (the one egui uses) has every Vietnamese letter.
/// Segoe UI, Arial, SF, DejaVu Sans and Noto Sans do; egui's bundled faces stop at Latin
/// Extended-A, so without one the interface stays English (as the web build does). Checked once.
pub fn vietnamese_font() -> Option<&'static std::path::Path> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        static FOUND: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
        FOUND
            .get_or_init(|| {
                let has_vietnamese = |p: &std::path::Path| {
                    read_capped(p, MAX_UI_FONT_BYTES)
                        .and_then(|bytes| snipecad_fonts::ttf::faces(&std::sync::Arc::new(bytes)).into_iter().next())
                        .is_some_and(|face| covers_vietnamese(&face))
                };
                ui_font_choice(installed(system_ui_candidates()), true, has_vietnamese)
            })
            .as_deref()
    }
    #[cfg(target_arch = "wasm32")]
    None
}

/// Whether the interface in `language` shows the Vietnamese letters (Tiếng Việt in the language
/// picker): the Vietnamese interface with [`vietnamese_font`], any other when the system interface
/// font it loads is that one.
pub fn shows_vietnamese(language: &str) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let loaded = || ui_font_choice(installed(system_ui_candidates()), false, |_| true);
        vietnamese_font().is_some_and(|v| language == "vi" || loaded().is_some_and(|p| p == v))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = language;
        false
    }
}

/// The faces `build.rs` embedded from craft-fonts that the interface loads, in order: every CJK
/// face, because file, layout and layer names can be Japanese or Chinese whatever the interface
/// shows (#513), with the interface's own face leading. A sans-serif face reads best, and a
/// Chinese interface takes the face with its own glyphs ahead of a Japanese one — a Japanese face
/// shares most ideographs but lacks the simplified-only ones (图 园 测), which would be tofu.
/// The Georgian and Hebrew faces follow in every language (egui's bundled faces carry no
/// Georgian or Hebrew glyphs, and the picker names them ქართული and עברית); العربية adds its Arabic
/// face after those, and தமிழ் its Tamil face.
fn embedded_ui_faces<'a>(faces: &[&'a snipecad_fonts::CraftFont], language: &str) -> Vec<&'a snipecad_fonts::CraftFont> {
    let cjk = |f: &&snipecad_fonts::CraftFont| f.style == "Regular" && f.scripts.iter().any(|s| matches!(*s, "Jpan" | "Hans" | "Hant"));
    let mut out: Vec<_> = faces.iter().copied().filter(cjk).collect();
    out.sort_by_key(|f| !f.family.contains("Gothic") && !f.family.contains("Sans"));
    if language.starts_with("zh") {
        out.sort_by_key(|f| !f.scripts.contains(&"Hans"));
    }
    out.extend(faces.iter().copied().filter(|f| f.style == "Regular" && f.scripts.contains(&"Geor")));
    out.extend(faces.iter().copied().filter(|f| f.style == "Regular" && f.scripts.contains(&"Hebr")));
    if language == "ar" {
        out.extend(faces.iter().copied().filter(|f| f.style == "Regular" && f.scripts.contains(&"Arab")));
    }
    if language == "ta" {
        out.extend(faces.iter().copied().filter(|f| f.style == "Regular" && f.scripts.contains(&"Taml")));
    }
    out
}

/// Largest interface font file read or embedded face copied (CJK collections are 15–60 MB).
const MAX_UI_FONT_BYTES: u64 = 96 * 1024 * 1024;

/// Whether `path` is a font file [`read_capped`] can take: it opens and holds 1 byte to
/// [`MAX_UI_FONT_BYTES`]. The font finders keep the first candidate that passes, so an empty,
/// oversized or unreadable one doesn't hide the readable ones after it.
#[cfg(not(target_arch = "wasm32"))]
fn openable(path: &std::path::Path) -> bool {
    std::fs::File::open(path).and_then(|f| f.metadata()).is_ok_and(|m| m.is_file() && m.len() > 0 && m.len() <= MAX_UI_FONT_BYTES)
}

/// The first of `candidates` ([`installed`]) that is [`openable`].
#[cfg(not(target_arch = "wasm32"))]
fn first_font(candidates: &[&str]) -> Option<std::path::PathBuf> {
    installed(candidates).find(|p| openable(p))
}

#[cfg(not(target_arch = "wasm32"))]
fn read_capped(path: &std::path::Path, max: u64) -> Option<Vec<u8>> {
    use std::io::Read as _;
    let file = std::fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    if len == 0 || len > max {
        return None;
    }
    // Enforce the cap during the read too, even if the file grows after metadata was read.
    let mut bytes = Vec::new();
    file.take(max.saturating_add(1)).read_to_end(&mut bytes).ok()?;
    (!bytes.is_empty() && bytes.len() as u64 <= max).then_some(bytes)
}

/// The files among `candidates` this system has: those at their absolute paths (where the OS or
/// common packages put fonts), then the files with the same stems wherever the system keeps its
/// fonts (NixOS, Guix and Flatpak keep them outside /usr/share/fonts; the fonts crate looks where
/// fontconfig does, #674).
#[cfg(not(target_arch = "wasm32"))]
fn installed<'a>(candidates: &'a [&'a str]) -> impl Iterator<Item = std::path::PathBuf> + 'a {
    // The usual places first: the font database is only asked when a caller needs more than they
    // hold, because its first use walks every font directory on the machine.
    let direct = candidates.iter().map(std::path::PathBuf::from).filter(|p| p.is_file());
    let mut seen: Vec<std::path::PathBuf> = Vec::new();
    let by_stem =
        candidates.iter().filter_map(|c| std::path::Path::new(c).file_stem()?.to_str()).filter_map(snipecad_fonts::ttf::installed_font_path).filter(
            move |p| {
                !candidates.iter().any(|c| std::path::Path::new(c) == p) && !seen.contains(p) && {
                    seen.push(p.clone());
                    true
                }
            },
        );
    direct.chain(by_stem)
}

/// Installed-font candidates with Chinese characters, in preference order for the interface's
/// script: a Traditional Chinese interface takes the Traditional faces first (JhengHei before
/// YaHei, the TC OTF before the SC one), with the Simplified faces after them as fallbacks, so
/// a system with only one script still shows Chinese. Every other interface keeps the original
/// Simplified candidate list unchanged — but note the face taken from a collection on that list
/// does change (see [`cjk_face_index`]): on Linux, `NotoSansCJK-Regular.ttc` now yields its SC
/// face instead of index 0's JP face. That is a deliberate improvement (Simplified glyph shapes
/// for a Simplified interface), not an accident of the Traditional support.
#[cfg(not(target_arch = "wasm32"))]
fn cjk_candidates(traditional: bool) -> &'static [&'static str] {
    if cfg!(target_os = "macos") {
        if traditional {
            &[
                "/System/Library/Fonts/PingFang.ttc",
                "/System/Library/Fonts/Hiragino Sans CNS.ttc",
                "/System/Library/Fonts/STHeiti Light.ttc",
                "/System/Library/Fonts/Hiragino Sans GB.ttc",
            ]
        } else {
            &["/System/Library/Fonts/PingFang.ttc", "/System/Library/Fonts/STHeiti Light.ttc", "/System/Library/Fonts/Hiragino Sans GB.ttc"]
        }
    } else if cfg!(windows) {
        if traditional {
            &[
                // Microsoft JhengHei / MingLiU: the Traditional Chinese faces on a Taiwan
                // Windows install, ahead of YaHei / SimSun when both are present.
                "C:\\Windows\\Fonts\\msjh.ttc",
                "C:\\Windows\\Fonts\\msjh.ttf",
                "C:\\Windows\\Fonts\\mingliu.ttc",
                "C:\\Windows\\Fonts\\msyh.ttc",
                "C:\\Windows\\Fonts\\msyh.ttf",
                "C:\\Windows\\Fonts\\simsun.ttc",
            ]
        } else {
            &["C:\\Windows\\Fonts\\msyh.ttc", "C:\\Windows\\Fonts\\msyh.ttf", "C:\\Windows\\Fonts\\simsun.ttc"]
        }
    } else if traditional {
        &[
            "/usr/share/fonts/opentype/noto/NotoSansCJKtc-Regular.otf",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/opentype/noto/NotoSansCJKsc-Regular.otf",
            "/usr/local/share/fonts/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
            "/usr/share/fonts/wqy-microhei/wqy-microhei.ttc",
            "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
            "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
        ]
    } else {
        &[
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/opentype/noto/NotoSansCJKsc-Regular.otf",
            "/usr/local/share/fonts/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
            "/usr/share/fonts/wqy-microhei/wqy-microhei.ttc",
            "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
            "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
        ]
    }
}

/// Which face of a CJK collection serves the interface script, by name: a collection such as
/// NotoSansCJK-Regular.ttc holds JP/KR/SC/TC/HK faces and PingFang.ttc SC/TC/HK, so index 0 is
/// another region's glyph shapes. `names` holds every name record of each face
/// ([`snipecad_fonts::ttf::Face::family_names`]), and all of them are matched: a face localises
/// its name, so Microsoft JhengHei's first record reads 微軟正黑體 and only a later one
/// "Microsoft JhengHei" — matching the first record alone would miss it. Names are compared
/// normalised (lowercase, spaces/hyphens/underscores removed), so raw and pre-normalised
/// records both work. `None` when no face names the script (a plain font file, or a collection
/// of one script), leaving the first face.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn cjk_face_index(names: &[Vec<String>], traditional: bool) -> Option<usize> {
    let markers: &[&str] = if traditional {
        &["cjktc", "sanstc", "cns", "jhenghei", "mingliu", "pingfangtc", "heititc", "微軟正黑體", "細明體"]
    } else {
        &["cjksc", "sanssc", "sansgb", "yahei", "simsun", "pingfangsc", "heitisc", "微軟雅黑", "宋体"]
    };
    let norm = |s: &str| s.chars().filter(|c| !matches!(c, ' ' | '-' | '_')).flat_map(char::to_lowercase).collect::<String>();
    names.iter().position(|face| face.iter().any(|name| markers.iter().any(|m| norm(name).contains(m))))
}

/// The face of a CJK font file for the interface script ([`cjk_face_index`]), else its first.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn cjk_face(bytes: std::sync::Arc<Vec<u8>>, traditional: bool) -> Option<snipecad_fonts::ttf::Face> {
    let faces = snipecad_fonts::ttf::faces(&bytes);
    let names: Vec<Vec<String>> = faces.iter().map(|f| f.family_names()).collect();
    let index = cjk_face_index(&names, traditional).unwrap_or(0);
    faces.into_iter().nth(index)
}

/// An installed face with Chinese characters for `language`'s script: the Traditional Chinese
/// interface prefers Traditional faces ([`cjk_candidates`]) and, inside a collection, the
/// Traditional regional face. Fonts are never bundled (only looked for where the OS or common
/// packages put them). Each script's answer is checked once and cached, so capability checks
/// and `install_fonts` observe the same face.
pub fn cjk_face_for(language: &str) -> Option<&'static snipecad_fonts::ttf::Face> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        static SIMPLIFIED: std::sync::OnceLock<Option<snipecad_fonts::ttf::Face>> = std::sync::OnceLock::new();
        static TRADITIONAL: std::sync::OnceLock<Option<snipecad_fonts::ttf::Face>> = std::sync::OnceLock::new();
        let traditional = language == "zh-TW";
        let found = if traditional { &TRADITIONAL } else { &SIMPLIFIED };
        found
            .get_or_init(|| {
                installed(cjk_candidates(traditional))
                    .find_map(|p| read_capped(&p, MAX_UI_FONT_BYTES).and_then(|bytes| cjk_face(std::sync::Arc::new(bytes), traditional)))
            })
            .as_ref()
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = language;
        None
    }
}

/// An installed font with Arabic glyphs, for the العربية interface; fonts are never bundled
/// (only looked for where the OS or common packages put them). Checked once.
pub fn arabic_font() -> Option<&'static std::path::Path> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        static FOUND: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
        FOUND
            .get_or_init(|| {
                let candidates: &[&str] = if cfg!(target_os = "macos") {
                    &[
                        "/System/Library/Fonts/GeezaPro.ttc",
                        "/System/Library/Fonts/Supplemental/Geeza Pro.ttf",
                        "/System/Library/Fonts/Supplemental/Al Nile.ttc",
                        "/System/Library/Fonts/Supplemental/Baghdad.ttf",
                    ]
                } else if cfg!(windows) {
                    &[
                        "C:\\Windows\\Fonts\\segoeui.ttf",
                        "C:\\Windows\\Fonts\\tahoma.ttf",
                        "C:\\Windows\\Fonts\\trado.ttf",
                        "C:\\Windows\\Fonts\\arabtype.ttf",
                        "C:\\Windows\\Fonts\\arial.ttf",
                    ]
                } else {
                    &[
                        "/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf",
                        "/usr/share/fonts/noto/NotoSansArabic-Regular.ttf",
                        "/usr/share/fonts/opentype/noto/NotoSansArabic-Regular.ttf",
                        "/usr/share/fonts/truetype/noto/NotoNaskhArabic-Regular.ttf",
                        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                        "/usr/share/fonts/TTF/DejaVuSans.ttf",
                        "/usr/share/fonts/truetype/amiri/Amiri-Regular.ttf",
                        "/usr/share/fonts/truetype/kacst/KacstOne.ttf",
                    ]
                };
                first_font(candidates)
            })
            .as_deref()
    }
    #[cfg(target_arch = "wasm32")]
    None
}

/// The Hebrew letters the עברית interface shows: its catalog and its own name.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn hebrew_letters() -> &'static std::collections::BTreeSet<char> {
    static LETTERS: std::sync::OnceLock<std::collections::BTreeSet<char>> = std::sync::OnceLock::new();
    LETTERS.get_or_init(|| {
        include_str!("i18n/he.tsv")
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| line.split('\t').nth(2))
            .flat_map(str::chars)
            .chain("עברית".chars())
            .filter(|c| ('\u{05d0}'..='\u{05ea}').contains(c))
            .collect()
    })
}

/// Whether `face` has every Hebrew letter the עברית interface shows (rejects malformed fonts and
/// Latin-only faces).
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn covers_hebrew(face: &snipecad_fonts::ttf::Face) -> bool {
    hebrew_letters().iter().all(|c| face.has_glyph(*c))
}

/// The first face of a font file (the one egui uses) when it covers the עברית interface.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn hebrew_face(bytes: std::sync::Arc<Vec<u8>>) -> Option<snipecad_fonts::ttf::Face> {
    snipecad_fonts::ttf::faces(&bytes).into_iter().find(covers_hebrew)
}

#[cfg(not(target_arch = "wasm32"))]
fn first_hebrew_face(paths: impl IntoIterator<Item = std::path::PathBuf>, max_bytes: u64) -> Option<snipecad_fonts::ttf::Face> {
    paths.into_iter().find_map(|p| read_capped(&p, max_bytes).and_then(|bytes| hebrew_face(std::sync::Arc::new(bytes))))
}

/// An installed font with Hebrew glyphs, for the עברית interface; fonts are never bundled
/// (only looked for where the OS or common packages put them). Caches the validated face so
/// capability checks (`can_show("he")`) and `install_fonts` observe the exact same font data.
pub fn hebrew_font() -> Option<&'static snipecad_fonts::ttf::Face> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        static FOUND: std::sync::OnceLock<Option<snipecad_fonts::ttf::Face>> = std::sync::OnceLock::new();
        FOUND
            .get_or_init(|| {
                let candidates: &[&str] = if cfg!(target_os = "macos") {
                    &[
                        "/System/Library/Fonts/SFHebrew.ttf",
                        "/System/Library/Fonts/Supplemental/ArialHB.ttc",
                        "/System/Library/Fonts/Supplemental/Raanana.ttc",
                        "/Library/Fonts/Arial.ttf",
                    ]
                } else if cfg!(windows) {
                    &[
                        "C:\\Windows\\Fonts\\segoeui.ttf",
                        "C:\\Windows\\Fonts\\tahoma.ttf",
                        "C:\\Windows\\Fonts\\arial.ttf",
                        "C:\\Windows\\Fonts\\david.ttf",
                    ]
                } else {
                    &[
                        "/usr/share/fonts/truetype/noto/NotoSansHebrew-Regular.ttf",
                        "/usr/share/fonts/noto/NotoSansHebrew-Regular.ttf",
                        "/usr/share/fonts/opentype/noto/NotoSansHebrew-Regular.ttf",
                        "/usr/share/fonts/google-noto-vf/NotoSansHebrew[wdth,wght].ttf",
                        "/usr/share/fonts/truetype/noto/NotoSansHebrew[wdth,wght].ttf",
                        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                        "/usr/share/fonts/TTF/DejaVuSans.ttf",
                        "/usr/share/fonts/truetype/freefont/FreeSans.ttf",
                    ]
                };
                first_hebrew_face(installed(candidates), MAX_UI_FONT_BYTES)
            })
            .as_ref()
    }
    #[cfg(target_arch = "wasm32")]
    None
}

/// The Tamil letters the Tamil interface shows: its catalog and its own name.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn tamil_letters() -> &'static std::collections::BTreeSet<char> {
    static LETTERS: std::sync::OnceLock<std::collections::BTreeSet<char>> = std::sync::OnceLock::new();
    LETTERS.get_or_init(|| {
        include_str!("i18n/ta.tsv")
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| line.split('\t').nth(2))
            .flat_map(str::chars)
            .chain("தமிழ்".chars())
            .filter(|c| ('\u{0b80}'..='\u{0bff}').contains(c))
            .collect()
    })
}

/// Whether `face` has every Tamil letter the Tamil interface shows (rejects malformed fonts and
/// faces without Tamil).
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn covers_tamil(face: &snipecad_fonts::ttf::Face) -> bool {
    tamil_letters().iter().all(|c| face.has_glyph(*c))
}

/// An installed font with the Tamil letters, for the தமிழ் interface; fonts are never bundled
/// (only looked for where the OS or common packages put them). The file's first face, the one
/// egui uses, must have every Tamil letter the interface shows. Checked once.
pub fn tamil_font() -> Option<&'static std::path::Path> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        static FOUND: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
        FOUND
            .get_or_init(|| {
                let candidates: &[&str] = if cfg!(target_os = "macos") {
                    &[
                        "/System/Library/Fonts/Supplemental/Tamil Sangam MN.ttc",
                        "/System/Library/Fonts/Tamil Sangam MN.ttc",
                        "/System/Library/Fonts/Supplemental/Tamil MN.ttc",
                        "/System/Library/Fonts/Supplemental/InaiMathi-MN.ttc",
                    ]
                } else if cfg!(windows) {
                    &[
                        "C:\\Windows\\Fonts\\Nirmala.ttc",
                        "C:\\Windows\\Fonts\\Nirmala.ttf",
                        "C:\\Windows\\Fonts\\latha.ttf",
                        "C:\\Windows\\Fonts\\vijaya.ttf",
                    ]
                } else {
                    &[
                        "/usr/share/fonts/truetype/noto/NotoSansTamil-Regular.ttf",
                        "/usr/share/fonts/noto/NotoSansTamil-Regular.ttf",
                        "/usr/share/fonts/google-noto/NotoSansTamil-Regular.ttf",
                        "/usr/share/fonts/google-noto-vf/NotoSansTamil[wght].ttf",
                        "/usr/share/fonts/truetype/noto/NotoSansTamilUI-Regular.ttf",
                        "/usr/share/fonts/truetype/lohit-tamil/Lohit-Tamil.ttf",
                        "/usr/share/fonts/lohit-tamil/Lohit-Tamil.ttf",
                        "/usr/share/fonts/truetype/samyak-fonts/Samyak-Tamil.ttf",
                    ]
                };
                let covers = |p: &std::path::Path| {
                    read_capped(p, MAX_UI_FONT_BYTES)
                        .and_then(|bytes| snipecad_fonts::ttf::faces(&std::sync::Arc::new(bytes)).into_iter().next())
                        .is_some_and(|face| covers_tamil(&face))
                };
                candidates.iter().map(std::path::PathBuf::from).find(|p| covers(p))
            })
            .as_deref()
    }
    #[cfg(target_arch = "wasm32")]
    None
}

/// Whether the interface in `language` shows the Tamil letters (தமிழ் in the language picker): only
/// the Tamil interface loads a Tamil font, so only it does.
pub fn shows_tamil(language: &str) -> bool {
    language == "ta" && can_show("ta")
}

/// The Bangla letters the Bangla interface shows: its catalog, its own name and the danda (।),
/// which Unicode keeps in the Devanagari block.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn bangla_letters() -> &'static std::collections::BTreeSet<char> {
    static LETTERS: std::sync::OnceLock<std::collections::BTreeSet<char>> = std::sync::OnceLock::new();
    LETTERS.get_or_init(|| {
        include_str!("i18n/bn.tsv")
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| line.split('\t').nth(2))
            .flat_map(str::chars)
            .chain("বাংলা".chars())
            .filter(|c| ('\u{0980}'..='\u{09ff}').contains(c) || *c == '।')
            .collect()
    })
}

/// Whether `face` has every Bangla letter the Bangla interface shows (rejects malformed fonts and
/// faces without Bangla).
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn covers_bangla(face: &snipecad_fonts::ttf::Face) -> bool {
    bangla_letters().iter().all(|c| face.has_glyph(*c))
}

/// An installed font with the Bangla letters, for the বাংলা interface, checked as [`tamil_font`] is
/// and looked for wherever the system keeps its fonts, the user's own included. Checked once.
pub fn bangla_font() -> Option<&'static std::path::Path> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        static FOUND: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
        FOUND
            .get_or_init(|| {
                let candidates: &[&str] = if cfg!(target_os = "macos") {
                    &[
                        "/System/Library/Fonts/KohinoorBangla.ttc",
                        "/System/Library/Fonts/Supplemental/Bangla Sangam MN.ttc",
                        "/System/Library/Fonts/Supplemental/Bangla MN.ttc",
                    ]
                } else if cfg!(windows) {
                    &["C:\\Windows\\Fonts\\Nirmala.ttc", "C:\\Windows\\Fonts\\Nirmala.ttf", "C:\\Windows\\Fonts\\vrinda.ttf"]
                } else {
                    &[
                        "/usr/share/fonts/truetype/noto/NotoSansBengali-Regular.ttf",
                        "/usr/share/fonts/noto/NotoSansBengali-Regular.ttf",
                        "/usr/share/fonts/google-noto/NotoSansBengali-Regular.ttf",
                        "/usr/share/fonts/google-noto-vf/NotoSansBengali[wght].ttf",
                        "/usr/share/fonts/truetype/noto/NotoSansBengaliUI-Regular.ttf",
                        "/usr/share/fonts/truetype/lohit-bengali/Lohit-Bengali.ttf",
                        "/usr/share/fonts/lohit-bengali/Lohit-Bengali.ttf",
                    ]
                };
                let covers = |p: &std::path::Path| {
                    read_capped(p, MAX_UI_FONT_BYTES)
                        .and_then(|bytes| snipecad_fonts::ttf::faces(&std::sync::Arc::new(bytes)).into_iter().next())
                        .is_some_and(|face| covers_bangla(&face))
                };
                installed(candidates).find(|p| covers(p))
            })
            .as_deref()
    }
    #[cfg(target_arch = "wasm32")]
    None
}

/// Whether the interface in `language` shows the Bangla letters (বাংলা in the language picker): only
/// the Bangla interface loads a Bangla font, so only it does.
pub fn shows_bangla(language: &str) -> bool {
    language == "bn" && can_show("bn")
}

/// The Thai letters, vowels and tone marks the Thai interface shows: its catalog and its own name.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn thai_letters() -> &'static std::collections::BTreeSet<char> {
    static LETTERS: std::sync::OnceLock<std::collections::BTreeSet<char>> = std::sync::OnceLock::new();
    LETTERS.get_or_init(|| {
        include_str!("i18n/th.tsv")
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| line.split('\t').nth(2))
            .flat_map(str::chars)
            .chain("ไทย".chars())
            .filter(|c| ('\u{0e00}'..='\u{0e7f}').contains(c))
            .collect()
    })
}

/// Whether `face` has every Thai character the Thai interface shows (rejects malformed fonts and
/// faces without Thai, such as a Latin-only file at a Thai font's usual path).
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn covers_thai(face: &snipecad_fonts::ttf::Face) -> bool {
    thai_letters().iter().all(|c| face.has_glyph(*c))
}

/// An installed font with the Thai letters, for the ไทย interface, checked as [`bangla_font`] is.
/// Checked once.
pub fn thai_font() -> Option<&'static std::path::Path> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        static FOUND: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
        FOUND
            .get_or_init(|| {
                let candidates: &[&str] = if cfg!(target_os = "macos") {
                    &[
                        "/System/Library/Fonts/Supplemental/Thonburi.ttc",
                        "/System/Library/Fonts/Thonburi.ttc",
                        "/System/Library/Fonts/Supplemental/Ayuthaya.ttf",
                    ]
                } else if cfg!(windows) {
                    &["C:\\Windows\\Fonts\\LeelawUI.ttf", "C:\\Windows\\Fonts\\leelawad.ttf", "C:\\Windows\\Fonts\\tahoma.ttf"]
                } else {
                    &[
                        "/usr/share/fonts/truetype/noto/NotoSansThai-Regular.ttf",
                        "/usr/share/fonts/noto/NotoSansThai-Regular.ttf",
                        "/usr/share/fonts/google-noto/NotoSansThai-Regular.ttf",
                        "/usr/share/fonts/google-noto-vf/NotoSansThai[wdth,wght].ttf",
                        "/usr/share/fonts/truetype/tlwg/Loma.ttf",
                        "/usr/share/fonts/truetype/tlwg/Garuda.ttf",
                    ]
                };
                let covers = |p: &std::path::Path| {
                    read_capped(p, MAX_UI_FONT_BYTES)
                        .and_then(|bytes| snipecad_fonts::ttf::faces(&std::sync::Arc::new(bytes)).into_iter().next())
                        .is_some_and(|face| covers_thai(&face))
                };
                installed(candidates).find(|p| covers(p))
            })
            .as_deref()
    }
    #[cfg(target_arch = "wasm32")]
    None
}

/// Whether the interface in `language` shows the Thai letters (ไทย in the language picker): only
/// the Thai interface loads the validated Thai font, so only it does.
pub fn shows_thai(language: &str) -> bool {
    language == "th" && can_show("th")
}

/// The Hangul letters the Korean interface shows: its catalog and its own name.
fn hangul_letters() -> &'static std::collections::BTreeSet<char> {
    static LETTERS: std::sync::OnceLock<std::collections::BTreeSet<char>> = std::sync::OnceLock::new();
    LETTERS.get_or_init(|| {
        include_str!("i18n/ko.tsv")
            .lines()
            .filter_map(|line| line.split('\t').nth(2))
            .flat_map(str::chars)
            .chain("한국어".chars())
            .filter(|c| matches!(c, '\u{1100}'..='\u{11ff}' | '\u{3130}'..='\u{318f}' | '\u{a960}'..='\u{a97f}' | '\u{ac00}'..='\u{d7ff}'))
            .collect()
    })
}

/// Whether `face` has every Hangul letter the Korean interface shows (rejects malformed fonts
/// and Chinese- or Japanese-only faces).
fn covers_hangul(face: &snipecad_fonts::ttf::Face) -> bool {
    hangul_letters().iter().all(|c| face.has_glyph(*c))
}

/// The first face of a font file (the one egui uses) when it covers the Korean interface.
fn korean_face(bytes: std::sync::Arc<Vec<u8>>) -> Option<snipecad_fonts::ttf::Face> {
    snipecad_fonts::ttf::faces(&bytes).into_iter().find(covers_hangul)
}

/// Whether an installed CJK face ([`cjk_face_for`], either script's) or an embedded CJK face
/// already shows Hangul (Noto
/// Sans CJK, Microsoft YaHei, PingFang do). Only asked about Korean, so other interfaces never read
/// the font. Checked once.
pub fn cjk_covers_hangul() -> bool {
    static COVERS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *COVERS.get_or_init(|| {
        #[cfg(not(target_arch = "wasm32"))]
        {
            // egui uses a collection's first face, and each letter from the first font with it.
            let first_covers = |p: &std::path::Path| {
                read_capped(p, MAX_UI_FONT_BYTES)
                    .and_then(|bytes| snipecad_fonts::ttf::faces(&std::sync::Arc::new(bytes)).into_iter().next())
                    .is_some_and(|face| covers_hangul(&face))
            };
            if cjk_font().is_some_and(first_covers) {
                return true;
            }
        }
        snipecad_fonts::CRAFT_FONTS
            .iter()
            .filter(|f| f.style == "Regular" && f.scripts.iter().any(|s| matches!(*s, "Jpan" | "Hans" | "Hant")))
            .any(|f| snipecad_fonts::ttf::faces(&std::sync::Arc::new(f.bytes.to_vec())).first().is_some_and(covers_hangul))
    })
}

/// A Hangul font for the Korean interface when the CJK fonts don't cover it: a Korean face from
/// the optional craft-fonts input, else one installed where the OS or common packages put it.
/// Nothing is bundled or downloaded; without one the interface stays English. Only looked for
/// when Korean is asked about. Checked once; collections are scanned with the fonts crate's
/// face-count cap and reads are capped.
pub fn korean_font() -> Option<&'static snipecad_fonts::ttf::Face> {
    static FOUND: std::sync::OnceLock<Option<snipecad_fonts::ttf::Face>> = std::sync::OnceLock::new();
    FOUND
        .get_or_init(|| {
            for font in snipecad_fonts::CRAFT_FONTS.iter().filter(|f| f.scripts.iter().any(|s| matches!(*s, "Hang" | "Kore"))) {
                if font.bytes.len() as u64 > MAX_UI_FONT_BYTES {
                    continue;
                }
                if let Some(face) = korean_face(std::sync::Arc::new(font.bytes.to_vec())) {
                    return Some(face);
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let candidates: &[&str] = if cfg!(target_os = "macos") {
                    &[
                        "/System/Library/Fonts/AppleSDGothicNeo.ttc",
                        "/System/Library/Fonts/Supplemental/AppleGothic.ttf",
                        "/Library/Fonts/NanumGothic.ttf",
                    ]
                } else if cfg!(windows) {
                    &["C:\\Windows\\Fonts\\malgun.ttf", "C:\\Windows\\Fonts\\gulim.ttc"]
                } else {
                    &[
                        "/usr/share/fonts/truetype/nanum/NanumGothic.ttf",
                        "/usr/share/fonts/nanum/NanumGothic.ttf",
                        "/usr/share/fonts/opentype/noto/NotoSansCJKkr-Regular.otf",
                        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
                        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
                        "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
                        "/usr/local/share/fonts/nanum/NanumGothic.ttf",
                        "/usr/local/share/fonts/noto/NotoSansCJK-Regular.ttc",
                    ]
                };
                for path in installed(candidates) {
                    if let Some(face) = read_capped(&path, MAX_UI_FONT_BYTES).and_then(|bytes| korean_face(std::sync::Arc::new(bytes))) {
                        return Some(face);
                    }
                }
            }
            None
        })
        .as_ref()
}

/// Whether the interface in `language` shows Hangul (the Korean name in the language picker):
/// in every language when the CJK fonts cover it, in a Korean interface with [`korean_font`].
pub fn shows_hangul(language: &str) -> bool {
    cjk_covers_hangul() || (language == "ko" && korean_font().is_some())
}

/// Whether the interface can show `language` without missing-glyph boxes: Chinese needs a font
/// with its glyphs (installed, or the CJK face this build embedded from craft-fonts), Korean a
/// font with Hangul, العربية an installed Arabic font or the embedded Arabic face, Tiếng Việt a
/// system interface font with its tone-marked letters ([`vietnamese_font`]), ქართული the
/// embedded Georgian face, தமிழ் an installed Tamil font ([`tamil_font`]) or the embedded Tamil face,
/// বাংলা an installed Bangla font ([`bangla_font`]) or the embedded Bangla face, and ไทย an
/// installed Thai font ([`thai_font`]) or the embedded Thai face.
pub fn can_show(language: &str) -> bool {
    match language {
        "ko" => shows_hangul("ko"),
        "vi" => vietnamese_font().is_some(),
        "ar" => arabic_font().is_some() || embedded_script("Arab"),
        "he" => hebrew_font().is_some() || embedded_script("Hebr"),
        "ka" => embedded_script("Geor"),
        "ta" => tamil_font().is_some() || embedded_script("Taml"),
        "bn" => bangla_font().is_some() || embedded_script("Beng"),
        "th" => thai_font().is_some() || embedded_script("Thai"),
        // Traditional Chinese needs a Hant face (or an installed CJK font, which covers
        // both scripts); a Hans-only embedded face lacks Traditional-only glyphs.
        "zh-TW" => cjk_face_for("zh-TW").is_some() || embedded_script("Hant"),
        l if l.starts_with("zh") => cjk_face_for(l).is_some() || embedded_script("Hans") || embedded_script("Hant"),
        _ => true,
    }
}

/// Whether a face this build embedded from craft-fonts carries `script` (ISO 15924). The web
/// build has no system fonts, so there the interface rides on the embedded faces alone; the
/// Korean gate already asks this way ([`korean_font`]) and Arabic and Chinese match it. Only a
/// build made with `CRAFT_FONTS_DIR` embeds any (`build.rs`), so the rest is unchanged.
fn embedded_script(script: &str) -> bool {
    any_script(snipecad_fonts::CRAFT_FONTS, script)
}

/// Whether any face of `faces` carries `script` (ISO 15924), the question [`embedded_script`]
/// asks of the table this build embedded.
fn any_script(faces: &[snipecad_fonts::CraftFont], script: &str) -> bool {
    faces.iter().any(|f| f.style == "Regular" && f.scripts.contains(&script))
}

/// egui's visuals for `theme`, from its tokens.
fn visuals(theme: Theme) -> Visuals {
    let t = Tokens::of(theme);
    let mut v = match theme {
        Theme::Dark => Visuals::dark(),
        Theme::Light => Visuals::light(),
    };
    v.panel_fill = t.panel;
    v.window_fill = t.chrome;
    v.extreme_bg_color = t.field;
    v.faint_bg_color = t.chrome_dark;
    v.override_text_color = Some(t.text);
    v.widgets.noninteractive.bg_fill = t.panel;
    v.widgets.noninteractive.fg_stroke.color = t.text;
    v.widgets.noninteractive.bg_stroke.color = t.border;
    v.widgets.inactive.bg_fill = t.control;
    v.widgets.inactive.weak_bg_fill = t.control;
    v.widgets.inactive.fg_stroke.color = t.text;
    v.widgets.hovered.bg_fill = t.control_hover;
    v.widgets.hovered.weak_bg_fill = t.control_hover;
    v.widgets.active.bg_fill = t.accent;
    v.widgets.active.weak_bg_fill = t.accent;
    v.selection.bg_fill = t.select_bg;
    v.window_stroke = egui::Stroke::new(1.0, t.border);
    let shadow = Color32::from_black_alpha(if theme == Theme::Dark { 90 } else { 40 });
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: shadow };
    v.window_corner_radius = egui::CornerRadius::same(6);
    v.menu_corner_radius = egui::CornerRadius::same(5);
    v
}

/// Install the styles of both themes and show `theme` (egui's own widgets, popups and menus
/// follow it; our own painting follows [`Tokens::get`]). `follow_system` is true for the
/// [`ThemePref::System`] choice, whose `theme` was resolved from the OS report.
pub fn apply(ctx: &egui::Context, theme: Theme, follow_system: bool) {
    set_active(theme);
    ctx.set_visuals_of(Theme::Dark, visuals(Theme::Dark));
    ctx.set_visuals_of(Theme::Light, visuals(Theme::Light));
    // A System choice keeps egui's own System preference: a concrete Light/Dark would pin the native
    // window appearance (winit then stops reporting OS changes) and the app would never follow again.
    ctx.set_theme(if follow_system { egui::ThemePreference::System } else { egui::ThemePreference::from(theme) });
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(6.0, 4.0);
        s.spacing.button_padding = egui::vec2(6.0, 3.0);
        s.spacing.interact_size.y = 20.0;
        s.text_styles.insert(egui::TextStyle::Body, body());
        s.text_styles.insert(egui::TextStyle::Button, body());
        s.text_styles.insert(egui::TextStyle::Small, small());
        s.text_styles.insert(egui::TextStyle::Monospace, mono());
    });
}

#[cfg(test)]
mod tests {

    /// An empty font file found first doesn't hide a readable one after it: the CJK, Arabic and
    /// Japanese fonts are kept only when [`super::read_capped`] can take them.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn an_unreadable_first_candidate_does_not_hide_the_next() {
        let dir = std::env::temp_dir().join(format!("snipecad-theme-fonts-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (empty, good) = (dir.join("SnipeCADEmptyTestFont.ttf"), dir.join("SnipeCADGoodTestFont.ttf"));
        std::fs::write(&empty, b"").unwrap();
        std::fs::write(&good, b"not empty").unwrap();
        let (e, g) = (empty.to_string_lossy().into_owned(), good.to_string_lossy().into_owned());
        let found = super::first_font(&[e.as_str(), g.as_str()]);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(found, Some(good));
    }

    /// The system interface font loaded: the first installed one, and for Vietnamese the first
    /// installed one with its letters (a later one when the first lacks them), including one
    /// found away from the candidates' own paths (a NixOS store path).
    #[test]
    fn the_vietnamese_interface_takes_the_first_installed_font_with_its_letters() {
        use std::path::{Path, PathBuf};
        let installed = || ["b.ttf", "c.ttf", "/nix/store/x/DejaVuSans.ttf"].map(PathBuf::from);
        let has_vietnamese = |p: &Path| p != Path::new("b.ttf");
        assert_eq!(super::ui_font_choice(installed(), false, has_vietnamese), Some(PathBuf::from("b.ttf")));
        assert_eq!(super::ui_font_choice(installed(), true, has_vietnamese), Some(PathBuf::from("c.ttf")));
        let only_found = |p: &Path| p.starts_with("/nix");
        assert_eq!(super::ui_font_choice(installed(), true, only_found), Some(PathBuf::from("/nix/store/x/DejaVuSans.ttf")));
        assert_eq!(super::ui_font_choice(installed(), true, |_| false), None);
    }

    /// Per-script installation keeps the Vietnamese primary face and cached language choice.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn vietnamese_primary_survives_installing_name_scripts() {
        let Some(_) = super::vietnamese_font() else { return };
        let ctx = egui::Context::default();
        super::install_fonts_for(&ctx, "vi", super::Scripts::THAI);
        let fonts = super::cached_language_fonts("vi");
        let data = fonts.font_data.get("system-ui").expect("Vietnamese primary");
        let face = snipecad_fonts::ttf::Face::new(std::sync::Arc::new(data.font.as_ref().as_ref().to_vec()), data.index).expect("valid face");
        assert!(super::covers_vietnamese(&face));
        assert_eq!(fonts.families[&egui::FontFamily::Proportional].first().map(String::as_str), Some("system-ui"));
        // A second installation must still choose the same language's primary face.
        super::install_fonts_for(&ctx, "vi", super::Scripts::NONE);
        assert!(std::sync::Arc::ptr_eq(data, &super::cached_language_fonts("vi").font_data["system-ui"]));
    }
    use snipecad_fonts::CraftFont;

    /// A face shaped like `build.rs` writes them, with no font file (as in `snipecad-fonts`).
    fn face(family: &'static str, scripts: &'static [&'static str]) -> CraftFont {
        CraftFont { family, style: "Regular", scripts, bytes: &[] }
    }

    const INDIC_SCRIPTS: [(&str, &str); 10] = [
        ("Deva", "हिन्दी"),
        ("Beng", "বাংলা"),
        ("Guru", "ਪੰਜਾਬੀ"),
        ("Gujr", "ગુજરાતી"),
        ("Orya", "ଓଡ଼ିଆ"),
        ("Taml", "தமிழ்"),
        ("Telu", "తెలుగు"),
        ("Knda", "ಕನ್ನಡ"),
        ("Mlym", "മലയാളം"),
        ("Sinh", "සිංහල"),
    ];

    /// The stack the app installs covers an Indic script exactly when a face this build embedded
    /// from craft-fonts (`CRAFT_FONTS_DIR`) carries it; without one, the script is missing from
    /// the stack itself and only the on-demand loader can supply it. Asserts for each of the 10
    /// scripts in either build, whatever fonts the host has.
    #[test]
    fn indic_scripts_covered_when_embedded_in_craft_fonts() {
        use craft_ui::fonts::{FontRef, Sample, missing_glyphs};

        let stack = super::build_font_stack("en");
        let family = FontRef::proportional();
        for (script, sample) in INDIC_SCRIPTS {
            let missing = missing_glyphs(&stack, &family, [Sample::new("en", script, sample)], false);
            assert_eq!(missing.is_empty(), super::embedded_script(script), "{script}: missing {missing:?}");
        }
    }

    /// With a font for an Indic script installed on the host, drawing text in that script after
    /// [`super::install_fonts`] loads it on demand (`SystemCandidates`). Scripts the host has no
    /// font for are skipped: the test above covers the stack without one.
    #[test]
    fn indic_scripts_fall_back_uniformly_without_craft_fonts() {
        use craft_ui::fonts::{FontCandidates as _, SystemCandidates};

        for (script, sample) in INDIC_SCRIPTS {
            let has_installed = SystemCandidates.files(script, None).into_iter().filter_map(|p| std::fs::read(p).ok()).any(|bytes| {
                let mut chars = sample.chars();
                let Some(first) = chars.next() else { return false };
                let Some(face_idx) = SystemCandidates.covers(&bytes, first) else { return false };
                chars.all(|c| SystemCandidates.covers(&bytes, c) == Some(face_idx))
            });
            if !has_installed {
                continue;
            }
            let ctx = egui::Context::default();
            crate::framework::install_headless(&ctx);
            super::install_fonts(&ctx, "en");
            for _ in 0..3 {
                let mut out = ctx.run_ui(Default::default(), |ui| {
                    ui.label(sample);
                });
                out.textures_delta.clear();
            }
            ctx.fonts_mut(|view| {
                for c in sample.chars() {
                    assert!(view.has_glyph(&egui::FontId::proportional(12.0), c), "missing {script} glyph {c} after on-demand load");
                }
            });
        }
    }

    #[test]
    fn korean_font_rejects_invalid_or_glyphless_files() {
        for bytes in [vec![], vec![0xff; 32], vec![0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]] {
            assert!(super::korean_face(std::sync::Arc::new(bytes)).is_none());
        }
    }

    /// A Bangla font counts only when its first face has every letter the interface shows, the
    /// danda and the nukta (য়, ড়) among them.
    #[test]
    fn bangla_font_needs_every_letter_of_the_bangla_interface() {
        let letters = super::bangla_letters();
        assert!("বাংলা".chars().chain(['্', '়', '।']).all(|c| letters.contains(&c)), "{letters:?}");
        for bytes in [vec![], vec![0xff; 32]] {
            assert!(snipecad_fonts::ttf::faces(&std::sync::Arc::new(bytes)).first().is_none_or(|f| !super::covers_bangla(f)));
        }
        if let Some(path) = super::bangla_font() {
            let face = std::fs::read(path).ok().and_then(|bytes| snipecad_fonts::ttf::faces(&std::sync::Arc::new(bytes)).into_iter().next());
            assert!(face.is_some_and(|f| super::covers_bangla(&f)), "{}", path.display());
        }
    }

    /// A Thai font counts only when its first face has every letter the interface shows: the
    /// catalog's consonants, vowels and tone marks and the language's own name among them.
    #[test]
    fn thai_font_needs_every_letter_of_the_thai_interface() {
        let letters = super::thai_letters();
        assert!("ไทย".chars().chain(['ก', '้', 'ำ']).all(|c| letters.contains(&c)), "{letters:?}");
        for bytes in [vec![], vec![0xff; 32]] {
            assert!(snipecad_fonts::ttf::faces(&std::sync::Arc::new(bytes)).first().is_none_or(|f| !super::covers_thai(f)));
        }
        if let Some(path) = super::thai_font() {
            let face = std::fs::read(path).ok().and_then(|bytes| snipecad_fonts::ttf::faces(&std::sync::Arc::new(bytes)).into_iter().next());
            assert!(face.is_some_and(|f| super::covers_thai(&f)), "{}", path.display());
        }
    }

    /// A Tamil font counts only when its first face has every Tamil letter the interface shows:
    /// the catalog's letters, its two-part and pre-base vowel signs and the language's own name
    /// among them.
    #[test]
    fn tamil_font_needs_every_letter_of_the_tamil_interface() {
        let letters = super::tamil_letters();
        assert!("தமிழ்".chars().chain(['ொ', 'ோ', 'ை']).all(|c| letters.contains(&c)), "{letters:?}");
        assert!(letters.iter().all(|c| ('\u{0b80}'..='\u{0bff}').contains(c)));
        for bytes in [vec![], vec![0xff; 32]] {
            assert!(snipecad_fonts::ttf::faces(&std::sync::Arc::new(bytes)).first().is_none_or(|f| !super::covers_tamil(f)));
        }
        if let Some(path) = super::tamil_font() {
            let face = std::fs::read(path).ok().and_then(|bytes| snipecad_fonts::ttf::faces(&std::sync::Arc::new(bytes)).into_iter().next());
            assert!(face.is_some_and(|f| super::covers_tamil(&f)), "{}", path.display());
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn hebrew_font_rejects_invalid_or_glyphless_files_and_keeps_usable_face() {
        let latin_only = egui::FontDefinitions::default().font_data["Hack"].font.as_ref().as_ref().to_vec();
        for bytes in [vec![], vec![0xff; 32], vec![0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], latin_only.clone()] {
            assert!(super::hebrew_face(std::sync::Arc::new(bytes)).is_none());
        }

        let dir = std::env::temp_dir().join(format!("snipecad-hebrew-font-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let missing = dir.join("missing.ttf");
        let empty = dir.join("empty.ttf");
        let oversized = dir.join("oversized.ttf");
        let corrupt = dir.join("corrupt.ttf");
        let glyphless = dir.join("latin_only.ttf");
        std::fs::write(&empty, b"").unwrap();
        std::fs::write(&oversized, vec![1u8; 64]).unwrap();
        std::fs::write(&corrupt, b"not-a-ttf").unwrap();
        std::fs::write(&glyphless, &latin_only).unwrap();

        assert!(super::first_hebrew_face([missing.clone(), empty.clone(), oversized.clone(), corrupt.clone(), glyphless.clone()], 32).is_none());

        if let Some(host_face) = super::hebrew_font() {
            let valid_copy = dir.join("valid_hebrew.ttf");
            std::fs::write(&valid_copy, host_face.bytes.as_slice()).unwrap();
            let chosen = super::first_hebrew_face([missing, empty, corrupt, glyphless, valid_copy], super::MAX_UI_FONT_BYTES)
                .expect("skips invalid and glyphless files to pick the valid Hebrew copy");
            assert_eq!(chosen.index, host_face.index);
            assert!(super::covers_hebrew(&chosen));
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn installed_or_embedded_hebrew_font_renders_picker_label_in_english_interface() {
        if !super::can_show("he") {
            return;
        }
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx);
        super::install_fonts(&ctx, "en");
        for _ in 0..3 {
            let mut output = ctx.run_ui(Default::default(), |ui| {
                ui.label("עברית");
            });
            output.textures_delta.clear();
        }
        ctx.fonts_mut(|view| {
            for c in "עברית".chars() {
                assert!(view.has_glyph(&egui::FontId::proportional(12.0), c), "missing Hebrew glyph {c} in English interface");
            }
        });
    }

    /// The installed CJK candidates lead with the interface script's faces: Traditional prefers
    /// JhengHei / the TC OTF and keeps the Simplified faces as fallbacks, while the Simplified
    /// list is the original one, with no Traditional-only files added.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn cjk_candidates_prefer_the_interface_script() {
        let position = |candidates: &[&str], needle: &str| candidates.iter().position(|c| c.contains(needle));
        let (traditional, simplified) = (super::cjk_candidates(true), super::cjk_candidates(false));
        if cfg!(windows) {
            assert!(position(traditional, "msjh") < position(traditional, "msyh"));
            assert!(position(simplified, "msyh").is_some() && position(simplified, "msjh").is_none());
        } else if cfg!(target_os = "macos") {
            assert!(position(traditional, "CNS") < position(traditional, "GB"));
            assert!(position(simplified, "GB").is_some() && position(simplified, "CNS").is_none());
        } else {
            assert!(position(traditional, "CJKtc") < position(traditional, "CJKsc"));
            assert!(position(simplified, "CJKsc").is_some() && position(simplified, "CJKtc").is_none());
        }
    }

    /// Inside a CJK collection the interface script's regional face is picked by name, not
    /// index 0 (JP in NotoSansCJK-Regular.ttc); a file naming no region keeps its first face.
    /// Every name record of a face is matched, not just the first: Microsoft JhengHei's first
    /// record reads 微軟正黑體, and only a later one carries the Latin marker.
    #[test]
    fn cjk_face_index_picks_the_regional_face() {
        let faces = |names: &[&[&str]]| names.iter().map(|face| face.iter().map(|n| n.to_string()).collect::<Vec<_>>()).collect::<Vec<_>>();
        let noto = faces(&[&["Noto Sans CJK JP"], &["Noto Sans CJK KR"], &["Noto Sans CJK SC"], &["Noto Sans CJK TC"], &["Noto Sans CJK HK"]]);
        assert_eq!(super::cjk_face_index(&noto, true), Some(3));
        assert_eq!(super::cjk_face_index(&noto, false), Some(2));
        let pingfang = faces(&[&["PingFang SC"], &["PingFang TC"], &["PingFang HK"]]);
        assert_eq!(super::cjk_face_index(&pingfang, true), Some(1));
        assert_eq!(super::cjk_face_index(&pingfang, false), Some(0));
        // msjh.ttc-style records: the localised name first, the Latin name after it. The
        // Traditional face is found through its later record (and its Chinese one), the
        // Simplified face likewise, and neither script claims the other's face.
        let microsoft = faces(&[&["微軟雅黑", "Microsoft YaHei"], &["微軟正黑體", "Microsoft JhengHei"]]);
        assert_eq!(super::cjk_face_index(&microsoft, true), Some(1));
        assert_eq!(super::cjk_face_index(&microsoft, false), Some(0));
        assert_eq!(super::cjk_face_index(&faces(&[&["微軟正黑體", "Microsoft JhengHei"]]), true), Some(0));
        assert_eq!(super::cjk_face_index(&faces(&[&["WenQuanYi Micro Hei"]]), true), None);
        assert_eq!(super::cjk_face_index(&faces(&[&[]]), false), None);
    }

    /// What the gate asks of the table: an embedded face of the script stands in for an installed
    /// font, which the web build never has. The default (no `CRAFT_FONTS_DIR`) table answers no,
    /// leaving the installed-font answer the gate had before.
    #[test]
    fn embedded_faces_answer_for_their_scripts() {
        let faces = [face("BIZ UDPGothic", &["Jpan", "Latn"]), face("Noto Sans Arabic", &["Arab"]), face("Noto Sans Georgian", &["Geor"])];
        assert!(super::any_script(&faces, "Jpan") && super::any_script(&faces, "Arab") && super::any_script(&faces, "Geor"));
        assert!(!super::any_script(&faces, "Hans") && !super::any_script(&faces, "Hant"));
        // A `Bold`-only face is not the interface's, and a script code is matched whole.
        let bold = CraftFont { family: "Some Han Bold", style: "Bold", scripts: &["Hans"], bytes: &[] };
        assert!(!super::any_script(&[bold], "Hans") && !super::any_script(&faces, "Ara"));
        assert!(!super::embedded_script("Hans") || super::can_show("zh"));
        // ქართული rides on the embedded Georgian face alone.
        assert_eq!(super::can_show("ka"), super::embedded_script("Geor"));
        // தமிழ் takes an installed Tamil font or the embedded Tamil face.
        assert!(super::any_script(&[face("Noto Sans Tamil", &["Taml"])], "Taml") && !super::any_script(&faces, "Taml"));
        assert_eq!(super::can_show("ta"), super::tamil_font().is_some() || super::embedded_script("Taml"));
        assert_eq!(super::can_show("bn"), super::bangla_font().is_some() || super::embedded_script("Beng"));
        assert_eq!(super::can_show("th"), super::thai_font().is_some() || super::embedded_script("Thai"));
        assert!(super::can_show("en") && super::can_show("uk"));
    }

    /// Every interface keeps the system UI face first in Proportional when available and
    /// immediately after Hack in Monospace, with special glyphs still covered.
    #[test]
    fn proportional_and_monospace_ordering_and_special_glyphs() {
        use craft_ui::fonts::FontRef;

        let prop = FontRef::proportional();
        let mono = FontRef::monospace();
        for language in crate::i18n::LANGUAGES.iter().map(|entry| entry.code) {
            let stack = super::build_font_stack(language);
            let prop_chain = stack.chain(&prop);
            let mono_chain = stack.chain(&mono);
            #[cfg(not(target_arch = "wasm32"))]
            let has_system_face = super::system_ui_font(language).is_some();
            #[cfg(target_arch = "wasm32")]
            let has_system_face = false;
            let primary_prop = if has_system_face { "system-ui" } else { "Inter-Regular" };
            assert_eq!(prop_chain.first().map(String::as_str), Some(primary_prop), "{language}: {prop_chain:?}");
            assert_eq!(mono_chain.first().map(String::as_str), Some("Hack"), "{language}: {mono_chain:?}");
            assert_eq!(mono_chain.iter().position(|name| name == "system-ui"), has_system_face.then_some(1), "{language}: {mono_chain:?}");
            // craft-ui's semibold roles draw in the same faces, system fallbacks included.
            assert_eq!(stack.chain(&FontRef::named(craft_ui::fonts::SEMIBOLD)), prop_chain, "{language}");
            if language == "vi" && has_system_face {
                assert!(super::can_show("vi"));
                assert!(super::shows_vietnamese("vi"));
            }
            if language == "ar" && super::arabic_font().is_some() {
                assert!(super::can_show("ar"));
                for chain in [prop_chain, mono_chain] {
                    assert!(chain.iter().skip(1).any(|name| name == "system-arabic"), "{language}: {chain:?}");
                }
            }
        }

        // Shortcut symbols, plus the glyphs `icons.rs` paints as Proportional text (− RemoveLeader,
        // ✳ BlockCreate, ❄ LayerFreeze). A missing one panics every kittest harness that draws
        // the toolbar, whatever the interface language.
        let proportional = ['\u{2318}', '\u{21e7}', '\u{21a9}', '\u{2026}', '\u{2212}', '\u{2733}', '\u{2744}'];
        let monospace = ['\u{2318}', '\u{21e7}', '\u{0394}'];
        for language in crate::i18n::LANGUAGES.iter().map(|entry| entry.code) {
            let ctx = egui::Context::default();
            super::install_fonts(&ctx, language);
            let mut output = ctx.run_ui(Default::default(), |_| {});
            output.textures_delta.clear();
            ctx.fonts_mut(|view| {
                for c in proportional {
                    assert!(view.has_glyph(&egui::FontId::proportional(12.0), c), "{language}: {c} (U+{:04X}) missing in Proportional", c as u32);
                }
                for c in monospace {
                    assert!(view.has_glyph(&egui::FontId::monospace(12.0), c), "{language}: {c} (U+{:04X}) missing in Monospace", c as u32);
                }
            });
        }
    }

    /// The Vietnamese interface puts its system face first in Proportional and right after Hack in
    /// Monospace (Monospace text stays monospaced), and both families show the tone-marked letters.
    #[test]
    fn the_vietnamese_system_face_leads_proportional_and_follows_hack_in_monospace() {
        use craft_ui::fonts::FontRef;

        if super::vietnamese_font().is_none() {
            return;
        }
        let stack = super::build_font_stack("vi");
        let prop = stack.chain(&FontRef::proportional());
        let mono = stack.chain(&FontRef::monospace());
        assert_eq!(prop.first().map(String::as_str), Some("system-ui"), "{prop:?}");
        assert_eq!(mono.iter().take(2).map(String::as_str).collect::<Vec<_>>(), ["Hack", "system-ui"], "{mono:?}");

        let ctx = egui::Context::default();
        super::install_fonts(&ctx, "vi");
        let mut output = ctx.run_ui(Default::default(), |_| {});
        output.textures_delta.clear();
        ctx.fonts_mut(|view| {
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                for c in "Tiếng Việt ệ ơ ư".chars() {
                    assert!(view.has_glyph(&egui::FontId::new(12.0, family.clone()), c), "missing {c} in {family:?}");
                }
            }
        });
    }

    /// With the craft-fonts Georgian face (release and web builds), every Mkhedruli letter and the
    /// picker's ქართული render in both families, in a Georgian and in an English interface.
    #[test]
    fn embedded_georgian_face_covers_the_alphabet_in_every_interface() {
        if !super::embedded_script("Geor") {
            return;
        }
        let letters: Vec<char> = ('ა'..='ჰ').chain("ქართული".chars()).collect();
        for language in ["ka", "en"] {
            let ctx = egui::Context::default();
            super::install_fonts(&ctx, language);
            let mut output = ctx.run_ui(Default::default(), |_| {});
            output.textures_delta.clear();
            ctx.fonts_mut(|view| {
                for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                    for c in &letters {
                        assert!(view.has_glyph(&egui::FontId::new(12.0, family.clone()), *c), "{language}: missing Georgian glyph {c} in {family:?}");
                    }
                }
            });
        }
    }

    /// On-demand web UI fonts resolve Devanagari ("हिन्दी देवनागरी") and other Indic scripts
    /// through `UiFonts::served_faces` without embedding them in the wasm binary.
    #[test]
    fn indic_text_resolves_via_served_faces() {
        let served = |family: &'static str, scripts: &'static [&'static str], start: u32, end: u32| {
            let coverage: &'static [u8] = Box::leak(craft_fonts_build::coverage::encode(&[(start, end)]).into_boxed_slice());
            craft_fonts_build::ServedFace { family, style: "Regular", scripts, index: 0, url: "fonts/ui/test.ttf", size: 1, integrity: "", coverage }
        };
        let faces = [
            served("Noto Sans Devanagari", &["Deva"], 0x0900, 0x097F),
            served("Noto Sans Bengali", &["Beng"], 0x0980, 0x09FF),
            served("Noto Sans Gurmukhi", &["Guru"], 0x0A00, 0x0A7F),
            served("Noto Sans Gujarati", &["Gujr"], 0x0A80, 0x0AFF),
            served("Noto Sans Oriya", &["Orya"], 0x0B00, 0x0B7F),
            served("Noto Sans Telugu", &["Telu"], 0x0C00, 0x0C7F),
            served("Noto Sans Kannada", &["Knda"], 0x0C80, 0x0CFF),
            served("Noto Sans Malayalam", &["Mlym"], 0x0D00, 0x0D7F),
        ];
        let stack = super::web_ui_fonts("en", &faces, None).stack();
        let prop = craft_ui::fonts::FontRef::proportional();
        for c in "हिन्दी देवनागरी".chars().filter(|c| !c.is_whitespace()) {
            let downloads = stack.downloads_for(&prop, c);
            assert!(
                downloads.iter().any(|f| f.family == "Noto Sans Devanagari"),
                "Devanagari U+{:04X} did not resolve to Noto Sans Devanagari: {downloads:?}",
                c as u32
            );
        }
        for (sample, expected) in [
            ('ব', "Noto Sans Bengali"),
            ('ਪ', "Noto Sans Gurmukhi"),
            ('ગ', "Noto Sans Gujarati"),
            ('ଓ', "Noto Sans Oriya"),
            ('త', "Noto Sans Telugu"),
            ('ಕ', "Noto Sans Kannada"),
            ('മ', "Noto Sans Malayalam"),
        ] {
            let downloads = stack.downloads_for(&prop, sample);
            assert!(downloads.iter().any(|f| f.family == expected), "Indic U+{:04X} did not resolve to {expected}: {downloads:?}", sample as u32);
        }
    }
}
