// Utility GUI for Horizon PE: a clean dark panel (Right Alt) with toggleable
// quality-of-life modules, and a Highlighter that boxes loaded player-shaped
// entities (NPCs) in a colour the player picks.
//
// The Highlighter is singleplayer-only by design: the glue refuses to draw it
// unless the window positively owns an unpublished integrated world, so it can
// never act as a player ESP on a server. This file is the pure part (settings,
// layout, hit-testing, nearest-first selection); `utility_gui_glue` and
// `utility_gui_screen` hold the game-facing code.

/// The mod's id (its settings folder), name and version.
pub const ID: &str = "utility_gui";
pub const NAME: &str = "Utility GUI";
pub const VERSION: &str = "1.0.0";
pub const DESCRIPTION: &str = "A clean utility panel on Right Alt: module toggles, coordinates and FPS readouts, and a Highlighter that boxes loaded NPCs in your colour. The Highlighter works in singleplayer only.";

/// The key that opens the panel, and its name in Options > Mods (rebindable
/// there; on touch it can be put on the HUD like any mod key).
pub const OPEN_KEY: &str = "open_gui";
pub const DEFAULT_KEY: &str = "key.keyboard.right.alt";

/// The most NPC boxes drawn at once: the nearest ones. The rest are counted,
/// not drawn, so a world with a huge accidental NPC spawn stays playable.
pub const MAX_BOXES: usize = 256;

/// Aurora Mint, the default highlight colour.
pub const DEFAULT_RGB: [u8; 3] = [0x62, 0xFF, 0xC8];

/// Colour presets on the settings side of the panel.
pub const PRESETS: [(&str, [u8; 3]); 5] = [
    ("Aurora Mint", DEFAULT_RGB),
    ("Amber", [0xFF, 0xC8, 0x5C]),
    ("Rose", [0xFF, 0x6B, 0x81]),
    ("Sky", [0x6B, 0xC8, 0xFF]),
    ("Violet", [0xC8, 0x8C, 0xFF]),
];

/// Panel colours (ARGB), matching the preview: near-black blue panel, a
/// lighter card, muted text, and the mint accent.
pub const PANEL: u32 = 0xF2_11181F;
pub const PANEL_EDGE: u32 = 0xFF_2A3644;
pub const CARD: u32 = 0xFF_1B242E;
pub const CARD_EDGE: u32 = 0xFF_2E3B49;
pub const INK: u32 = 0xFF_FFFFFF;
pub const MUTED: u32 = 0xFF_9FB0C0;
pub const ACCENT: u32 = 0xFF_62FFC8;
pub const ACCENT_DIM: u32 = 0xFF_173A30;
pub const TRACK: u32 = 0xFF_39434F;
pub const DIM: u32 = 0x99_000000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Category {
    All,
    Visual,
    Hud,
    Quality,
    Admin,
}

impl Category {
    pub const ALL: [Category; 5] = [
        Category::All,
        Category::Visual,
        Category::Hud,
        Category::Quality,
        Category::Admin,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Category::All => "All",
            Category::Visual => "Visual",
            Category::Hud => "HUD",
            Category::Quality => "Quality",
            Category::Admin => "Admin",
        }
    }

    fn shows(self, module: Module) -> bool {
        self == Category::All || module.category() == self
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Module {
    Highlighter,
    Labels,
    Fill,
    Fps,
    Coordinates,
    NpcCounter,
}

impl Module {
    pub const ALL: [Module; 6] = [
        Module::Highlighter,
        Module::Labels,
        Module::Fill,
        Module::Fps,
        Module::Coordinates,
        Module::NpcCounter,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Module::Highlighter => "Highlighter",
            Module::Labels => "Distance Labels",
            Module::Fill => "Box Fill",
            Module::Fps => "FPS Counter",
            Module::Coordinates => "Coordinates",
            Module::NpcCounter => "NPC Counter",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Module::Highlighter => "Box loaded NPCs (singleplayer)",
            Module::Labels => "Distance over each box",
            Module::Fill => "Tint inside each box",
            Module::Fps => "Frames per second",
            Module::Coordinates => "Position and facing",
            Module::NpcCounter => "Loaded NPC count note",
        }
    }

    pub fn category(self) -> Category {
        match self {
            Module::Highlighter | Module::Labels => Category::Visual,
            Module::Fps | Module::Coordinates => Category::Hud,
            Module::Fill => Category::Quality,
            Module::NpcCounter => Category::Admin,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Module::Highlighter => "highlighter",
            Module::Labels => "labels",
            Module::Fill => "fill",
            Module::Fps => "fps",
            Module::Coordinates => "coordinates",
            Module::NpcCounter => "npc_counter",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slider {
    Red,
    Green,
    Blue,
    Opacity,
    Distance,
}

impl Slider {
    pub const ALL: [Slider; 5] = [
        Slider::Red,
        Slider::Green,
        Slider::Blue,
        Slider::Opacity,
        Slider::Distance,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Slider::Red => "R",
            Slider::Green => "G",
            Slider::Blue => "B",
            Slider::Opacity => "Opacity",
            Slider::Distance => "Distance",
        }
    }
}

/// Everything the panel keeps, stored one value per setting file through
/// `native_setting` / `native_set_setting`, as Coordinates HUD does.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    pub highlighter: bool,
    pub labels: bool,
    pub fill: bool,
    pub fps: bool,
    pub coordinates: bool,
    pub npc_counter: bool,
    pub rgb: [u8; 3],
    /// Box opacity, 10..=100 percent.
    pub opacity: u8,
    /// How far the Highlighter looks, in blocks; 1024 is effectively
    /// "everything loaded".
    pub distance: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            highlighter: false,
            labels: true,
            fill: false,
            fps: false,
            coordinates: false,
            npc_counter: true,
            rgb: DEFAULT_RGB,
            opacity: 90,
            distance: 1024,
        }
    }
}

fn read_bool(stored: Option<String>, default: bool) -> bool {
    stored.map_or(default, |v| v.trim() == "true")
}

impl Settings {
    pub fn read(get: impl Fn(&str) -> Option<String>) -> Settings {
        let d = Settings::default();
        let channel = |key: &str, fallback: u8| {
            get(key)
                .and_then(|v| v.trim().parse::<u8>().ok())
                .unwrap_or(fallback)
        };
        Settings {
            highlighter: read_bool(get(Module::Highlighter.key()), d.highlighter),
            labels: read_bool(get(Module::Labels.key()), d.labels),
            fill: read_bool(get(Module::Fill.key()), d.fill),
            fps: read_bool(get(Module::Fps.key()), d.fps),
            coordinates: read_bool(get(Module::Coordinates.key()), d.coordinates),
            npc_counter: read_bool(get(Module::NpcCounter.key()), d.npc_counter),
            rgb: [
                channel("red", d.rgb[0]),
                channel("green", d.rgb[1]),
                channel("blue", d.rgb[2]),
            ],
            opacity: channel("opacity", d.opacity).clamp(10, 100),
            distance: get("distance")
                .and_then(|v| v.trim().parse::<u32>().ok())
                .unwrap_or(d.distance)
                .clamp(16, 1024),
        }
    }

    /// The values to keep, as `(key, value)` setting files.
    pub fn stored(self) -> Vec<(&'static str, String)> {
        let mut out: Vec<(&'static str, String)> = Module::ALL
            .iter()
            .map(|m| (m.key(), self.on(*m).to_string()))
            .collect();
        out.push(("red", self.rgb[0].to_string()));
        out.push(("green", self.rgb[1].to_string()));
        out.push(("blue", self.rgb[2].to_string()));
        out.push(("opacity", self.opacity.to_string()));
        out.push(("distance", self.distance.to_string()));
        out
    }

    pub fn on(self, module: Module) -> bool {
        match module {
            Module::Highlighter => self.highlighter,
            Module::Labels => self.labels,
            Module::Fill => self.fill,
            Module::Fps => self.fps,
            Module::Coordinates => self.coordinates,
            Module::NpcCounter => self.npc_counter,
        }
    }

    pub fn flip(&mut self, module: Module) {
        match module {
            Module::Highlighter => self.highlighter = !self.highlighter,
            Module::Labels => self.labels = !self.labels,
            Module::Fill => self.fill = !self.fill,
            Module::Fps => self.fps = !self.fps,
            Module::Coordinates => self.coordinates = !self.coordinates,
            Module::NpcCounter => self.npc_counter = !self.npc_counter,
        }
    }

    /// The highlight colour as ARGB at the chosen opacity.
    pub fn argb(self) -> u32 {
        let a = (u32::from(self.opacity) * 255 / 100) << 24;
        a | (u32::from(self.rgb[0]) << 16) | (u32::from(self.rgb[1]) << 8) | u32::from(self.rgb[2])
    }

    /// The box fill: the same colour, much fainter.
    pub fn fill_argb(self) -> u32 {
        let a = (u32::from(self.opacity) * 255 / 100 / 5) << 24;
        a | (self.argb() & 0x00FF_FFFF)
    }

    pub fn preset_name(self) -> Option<&'static str> {
        PRESETS
            .iter()
            .find(|(_, rgb)| *rgb == self.rgb)
            .map(|(name, _)| *name)
    }

    /// A slider's position, 0.0..=1.0.
    pub fn fraction(self, slider: Slider) -> f32 {
        match slider {
            Slider::Red => f32::from(self.rgb[0]) / 255.0,
            Slider::Green => f32::from(self.rgb[1]) / 255.0,
            Slider::Blue => f32::from(self.rgb[2]) / 255.0,
            Slider::Opacity => (f32::from(self.opacity) - 10.0) / 90.0,
            Slider::Distance => (self.distance as f32 - 16.0) / (1024.0 - 16.0),
        }
    }

    pub fn set_fraction(&mut self, slider: Slider, fraction: f32) {
        let f = fraction.clamp(0.0, 1.0);
        match slider {
            Slider::Red => self.rgb[0] = (f * 255.0).round() as u8,
            Slider::Green => self.rgb[1] = (f * 255.0).round() as u8,
            Slider::Blue => self.rgb[2] = (f * 255.0).round() as u8,
            Slider::Opacity => self.opacity = (10.0 + f * 90.0).round() as u8,
            Slider::Distance => {
                self.distance = (16.0 + f * (1024.0 - 16.0)).round() as u32;
            }
        }
    }

    pub fn slider_value(self, slider: Slider) -> String {
        match slider {
            Slider::Red => self.rgb[0].to_string(),
            Slider::Green => self.rgb[1].to_string(),
            Slider::Blue => self.rgb[2].to_string(),
            Slider::Opacity => format!("{}%", self.opacity),
            Slider::Distance => {
                if self.distance >= 1024 {
                    "All loaded".to_owned()
                } else {
                    format!("{}m", self.distance)
                }
            }
        }
    }
}

/// The Options > Mods settings page: one switch per module, then the colour.
pub fn page_labels(s: Settings) -> Vec<String> {
    let mut labels: Vec<String> = Module::ALL
        .iter()
        .map(|m| format!("{}: {}", m.name(), if s.on(*m) { "ON" } else { "OFF" }))
        .collect();
    labels.push(format!(
        "Highlight colour: {}",
        s.preset_name().unwrap_or("Custom")
    ));
    labels.push("Reset colour".to_owned());
    labels
}

/// A settings-page click: flip a module, cycle the colour preset, or reset it.
/// Whether anything changed.
pub fn page_click(s: &mut Settings, button: usize) -> bool {
    if let Some(module) = Module::ALL.get(button) {
        s.flip(*module);
        return true;
    }
    match button - Module::ALL.len() {
        0 => {
            let next = PRESETS
                .iter()
                .position(|(_, rgb)| *rgb == s.rgb)
                .map_or(0, |i| (i + 1) % PRESETS.len());
            s.rgb = PRESETS[next].1;
            true
        }
        1 => {
            s.rgb = DEFAULT_RGB;
            s.opacity = Settings::default().opacity;
            true
        }
        _ => false,
    }
}

/// Keeps the `cap` nearest candidates (entity id, distance squared), nearest
/// first, and answers how many there were in all.
pub fn select_nearest(candidates: &mut Vec<(u32, f64)>, cap: usize) -> usize {
    let total = candidates.len();
    candidates.sort_by(|a, b| a.1.total_cmp(&b.1));
    candidates.truncate(cap);
    total
}

/// The count note under the boxes: what is drawn, and what is merely loaded.
pub fn count_note(shown: usize, loaded: usize) -> String {
    if loaded == 0 {
        "NPCs: none loaded nearby".to_owned()
    } else if shown < loaded {
        format!("NPCs: showing nearest {shown} of {loaded} loaded")
    } else {
        format!("NPCs: {loaded} loaded")
    }
}

// ---- panel layout ------------------------------------------------------------

pub type Rect = [f32; 4];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Category(Category),
    Toggle(Module),
    Preset(usize),
    Slider(Slider, f32),
    Close,
}

pub struct Layout {
    pub panel: Rect,
    pub close: Rect,
    pub categories: Vec<(Category, Rect)>,
    pub cards: Vec<(Module, Rect, Rect)>,
    pub presets: Vec<Rect>,
    pub sliders: Vec<(Slider, Rect)>,
    /// Where the settings column starts, for its heading.
    pub settings_x: f32,
    pub body_top: f32,
    pub footer: Rect,
}

fn inside(x: f32, y: f32, r: Rect) -> bool {
    x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]
}

/// The panel on a `w` x `h` GUI: categories left, module cards in the middle,
/// the Highlighter settings on the right, a status footer under all of it.
pub fn layout(w: f32, h: f32, category: Category) -> Layout {
    let pw = (w - 12.0).min(580.0).max(280.0);
    let ph = (h - 12.0).min(330.0).max(200.0);
    let px = ((w - pw) / 2.0).floor();
    let py = ((h - ph) / 2.0).floor();
    let pad = 12.0;
    let header = 36.0;
    let footer_h = 24.0;
    let body_top = py + header;
    let body_h = ph - header - footer_h - 6.0;

    let cat_w = 84.0;
    let set_w = 164.0;
    let gap = 10.0;
    let cat_x = px + pad;
    let card_x = cat_x + cat_w + gap;
    let set_x = px + pw - pad - set_w;
    let card_w = (set_x - gap - card_x).max(120.0);

    let categories = Category::ALL
        .iter()
        .enumerate()
        .map(|(i, c)| (*c, [cat_x, body_top + i as f32 * 34.0, cat_w, 28.0]))
        .collect();

    let shown: Vec<Module> = Module::ALL
        .iter()
        .copied()
        .filter(|m| category.shows(*m))
        .collect();
    let n = shown.len().max(1) as f32;
    let card_h = ((body_h - (n - 1.0) * 6.0) / n).clamp(26.0, 46.0);
    let cards = shown
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let y = body_top + i as f32 * (card_h + 6.0);
            let card = [card_x, y, card_w, card_h];
            let toggle = [
                card_x + card_w - 46.0,
                y + (card_h - 20.0) / 2.0,
                38.0,
                20.0,
            ];
            (*m, card, toggle)
        })
        .collect();

    let preset_y = body_top + 34.0;
    let presets = (0..PRESETS.len())
        .map(|i| [set_x + i as f32 * 32.0, preset_y, 26.0, 26.0])
        .collect();
    let sliders = Slider::ALL
        .iter()
        .enumerate()
        .map(|(i, s)| (*s, [set_x, preset_y + 40.0 + i as f32 * 34.0, set_w, 14.0]))
        .collect();

    Layout {
        panel: [px, py, pw, ph],
        close: [px + pw - 34.0, py + 8.0, 24.0, 20.0],
        categories,
        cards,
        presets,
        sliders,
        settings_x: set_x,
        body_top,
        footer: [px + pad, py + ph - footer_h - 4.0, pw - pad * 2.0, footer_h],
    }
}

/// What a press at `(x, y)` does, if anything.
pub fn hit(layout: &Layout, x: f32, y: f32) -> Option<Action> {
    if inside(x, y, layout.close) {
        return Some(Action::Close);
    }
    for (category, rect) in &layout.categories {
        if inside(x, y, *rect) {
            return Some(Action::Category(*category));
        }
    }
    for (module, card, _) in &layout.cards {
        if inside(x, y, *card) {
            return Some(Action::Toggle(*module));
        }
    }
    for (i, rect) in layout.presets.iter().enumerate() {
        if inside(x, y, *rect) {
            return Some(Action::Preset(i));
        }
    }
    for (slider, rect) in &layout.sliders {
        // A little vertical slack: sliders are thin targets on a phone.
        let fat = [rect[0], rect[1] - 6.0, rect[2], rect[3] + 12.0];
        if inside(x, y, fat) {
            return Some(Action::Slider(*slider, (x - rect[0]) / rect[2]));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_aurora_mint_and_off() {
        let s = Settings::default();
        assert!(!s.highlighter);
        assert_eq!(s.rgb, [0x62, 0xFF, 0xC8]);
        assert_eq!(s.preset_name(), Some("Aurora Mint"));
        assert_eq!(s.argb() & 0x00FF_FFFF, 0x62FFC8);
    }

    #[test]
    fn settings_round_trip_through_files() {
        let mut s = Settings::default();
        s.highlighter = true;
        s.rgb = [10, 20, 30];
        s.opacity = 55;
        s.distance = 128;
        let stored = s.stored();
        let back = Settings::read(|key| {
            stored
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| v.clone())
        });
        assert_eq!(back, s);
        assert_eq!(Settings::read(|_| None), Settings::default());
    }

    #[test]
    fn sliders_move_the_colour() {
        let mut s = Settings::default();
        s.set_fraction(Slider::Red, 0.0);
        assert_eq!(s.rgb[0], 0);
        s.set_fraction(Slider::Opacity, 1.0);
        assert_eq!(s.opacity, 100);
        s.set_fraction(Slider::Distance, 1.0);
        assert_eq!(s.slider_value(Slider::Distance), "All loaded");
        assert_eq!(s.fraction(Slider::Green), 1.0);
    }

    #[test]
    fn page_clicks_flip_and_cycle() {
        let mut s = Settings::default();
        assert!(page_click(&mut s, 0));
        assert!(s.highlighter);
        assert!(page_click(&mut s, Module::ALL.len()));
        assert_eq!(s.rgb, PRESETS[1].1);
        assert!(page_click(&mut s, Module::ALL.len() + 1));
        assert_eq!(s.rgb, DEFAULT_RGB);
        assert!(!page_click(&mut s, 99));
    }

    #[test]
    fn nearest_first_with_a_cap() {
        let mut c: Vec<(u32, f64)> = (0..300).map(|i| (i, (300 - i) as f64)).collect();
        let total = select_nearest(&mut c, MAX_BOXES);
        assert_eq!(total, 300);
        assert_eq!(c.len(), MAX_BOXES);
        assert_eq!(c[0].0, 299);
        assert_eq!(
            count_note(256, 300),
            "NPCs: showing nearest 256 of 300 loaded"
        );
    }

    #[test]
    fn layout_hits_what_it_draws() {
        let l = layout(800.0, 450.0, Category::All);
        assert_eq!(l.cards.len(), Module::ALL.len());
        let (module, card, _) = l.cards[0];
        assert_eq!(
            hit(&l, card[0] + 4.0, card[1] + 4.0),
            Some(Action::Toggle(module))
        );
        let (category, rect) = l.categories[1];
        assert_eq!(
            hit(&l, rect[0] + 4.0, rect[1] + 4.0),
            Some(Action::Category(category))
        );
        let preset = l.presets[2];
        assert_eq!(
            hit(&l, preset[0] + 4.0, preset[1] + 4.0),
            Some(Action::Preset(2))
        );
        let (slider, rect) = l.sliders[0];
        match hit(&l, rect[0] + rect[2] / 2.0, rect[1] + 4.0) {
            Some(Action::Slider(s, f)) => {
                assert_eq!(s, slider);
                assert!((f - 0.5).abs() < 0.01);
            }
            other => panic!("expected a slider hit, got {other:?}"),
        }
        // A category page shows only its modules.
        let visual = layout(800.0, 450.0, Category::Visual);
        assert_eq!(visual.cards.len(), 2);
    }
}
