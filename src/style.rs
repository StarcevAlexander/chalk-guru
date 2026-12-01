use crate::detect::Level;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Foreground {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    Gray,
    RedBright,
    GreenBright,
    YellowBright,
    BlueBright,
    MagentaBright,
    CyanBright,
    WhiteBright,
}

impl Foreground {
    pub fn code(self) -> u8 {
        match self {
            Foreground::Black => 30,
            Foreground::Red => 31,
            Foreground::Green => 32,
            Foreground::Yellow => 33,
            Foreground::Blue => 34,
            Foreground::Magenta => 35,
            Foreground::Cyan => 36,
            Foreground::White => 37,
            Foreground::Gray => 90,
            Foreground::RedBright => 91,
            Foreground::GreenBright => 92,
            Foreground::YellowBright => 93,
            Foreground::BlueBright => 94,
            Foreground::MagentaBright => 95,
            Foreground::CyanBright => 96,
            Foreground::WhiteBright => 97,
        }
    }

    fn close_code(self) -> u8 {
        39
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Background {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    Gray,
    RedBright,
    GreenBright,
    YellowBright,
    BlueBright,
    MagentaBright,
    CyanBright,
    WhiteBright,
}

impl Background {
    pub fn code(self) -> u8 {
        match self {
            Background::Black => 40,
            Background::Red => 41,
            Background::Green => 42,
            Background::Yellow => 43,
            Background::Blue => 44,
            Background::Magenta => 45,
            Background::Cyan => 46,
            Background::White => 47,
            Background::Gray => 100,
            Background::RedBright => 101,
            Background::GreenBright => 102,
            Background::YellowBright => 103,
            Background::BlueBright => 104,
            Background::MagentaBright => 105,
            Background::CyanBright => 106,
            Background::WhiteBright => 107,
        }
    }

    fn close_code(self) -> u8 {
        49
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modifier {
    Bold,
    Dim,
    Italic,
    Underline,
    Inverse,
    Hidden,
    Strikethrough,
    Overline,
    Blink,
}

impl Modifier {
    pub fn open_code(self) -> u8 {
        match self {
            Modifier::Bold => 1,
            Modifier::Dim => 2,
            Modifier::Italic => 3,
            Modifier::Underline => 4,
            Modifier::Blink => 5,
            Modifier::Inverse => 7,
            Modifier::Hidden => 8,
            Modifier::Strikethrough => 9,
            Modifier::Overline => 53,
        }
    }

    pub fn close_code(self) -> u8 {
        match self {
            Modifier::Bold | Modifier::Dim => 22,
            Modifier::Italic => 23,
            Modifier::Underline => 24,
            Modifier::Blink => 25,
            Modifier::Inverse => 27,
            Modifier::Hidden => 28,
            Modifier::Strikethrough => 29,
            Modifier::Overline => 55,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    Foreground(Foreground),
    Background(Background),
    Fg256(u8),
    Bg256(u8),
    FgRgb(u8, u8, u8),
    BgRgb(u8, u8, u8),
    Modify(Modifier),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Style {
    parts: Vec<Part>,
}

pub fn chalk() -> Style {
    Style::default()
}

impl Style {
    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    pub fn is_plain(&self) -> bool {
        self.parts.is_empty()
    }

    pub(crate) fn with(mut self, part: Part) -> Self {
        self.parts.push(part);
        self
    }

    pub fn black(self) -> Self {
        self.with(Part::Foreground(Foreground::Black))
    }

    pub fn red(self) -> Self {
        self.with(Part::Foreground(Foreground::Red))
    }

    pub fn green(self) -> Self {
        self.with(Part::Foreground(Foreground::Green))
    }

    pub fn yellow(self) -> Self {
        self.with(Part::Foreground(Foreground::Yellow))
    }

    pub fn blue(self) -> Self {
        self.with(Part::Foreground(Foreground::Blue))
    }

    pub fn magenta(self) -> Self {
        self.with(Part::Foreground(Foreground::Magenta))
    }

    pub fn cyan(self) -> Self {
        self.with(Part::Foreground(Foreground::Cyan))
    }

    pub fn white(self) -> Self {
        self.with(Part::Foreground(Foreground::White))
    }

    pub fn gray(self) -> Self {
        self.with(Part::Foreground(Foreground::Gray))
    }

    pub fn red_bright(self) -> Self {
        self.with(Part::Foreground(Foreground::RedBright))
    }

    pub fn green_bright(self) -> Self {
        self.with(Part::Foreground(Foreground::GreenBright))
    }

    pub fn yellow_bright(self) -> Self {
        self.with(Part::Foreground(Foreground::YellowBright))
    }

    pub fn blue_bright(self) -> Self {
        self.with(Part::Foreground(Foreground::BlueBright))
    }

    pub fn magenta_bright(self) -> Self {
        self.with(Part::Foreground(Foreground::MagentaBright))
    }

    pub fn cyan_bright(self) -> Self {
        self.with(Part::Foreground(Foreground::CyanBright))
    }

    pub fn white_bright(self) -> Self {
        self.with(Part::Foreground(Foreground::WhiteBright))
    }

    pub fn bg_black(self) -> Self {
        self.with(Part::Background(Background::Black))
    }

    pub fn bg_red(self) -> Self {
        self.with(Part::Background(Background::Red))
    }

    pub fn bg_green(self) -> Self {
        self.with(Part::Background(Background::Green))
    }

    pub fn bg_yellow(self) -> Self {
        self.with(Part::Background(Background::Yellow))
    }

    pub fn bg_blue(self) -> Self {
        self.with(Part::Background(Background::Blue))
    }

    pub fn bg_magenta(self) -> Self {
        self.with(Part::Background(Background::Magenta))
    }

    pub fn bg_cyan(self) -> Self {
        self.with(Part::Background(Background::Cyan))
    }

    pub fn bg_white(self) -> Self {
        self.with(Part::Background(Background::White))
    }

    pub fn bg_gray(self) -> Self {
        self.with(Part::Background(Background::Gray))
    }

    pub fn bg_red_bright(self) -> Self {
        self.with(Part::Background(Background::RedBright))
    }

    pub fn bg_green_bright(self) -> Self {
        self.with(Part::Background(Background::GreenBright))
    }

    pub fn bg_yellow_bright(self) -> Self {
        self.with(Part::Background(Background::YellowBright))
    }

    pub fn bg_blue_bright(self) -> Self {
        self.with(Part::Background(Background::BlueBright))
    }

    pub fn bg_magenta_bright(self) -> Self {
        self.with(Part::Background(Background::MagentaBright))
    }

    pub fn bg_cyan_bright(self) -> Self {
        self.with(Part::Background(Background::CyanBright))
    }

    pub fn bg_white_bright(self) -> Self {
        self.with(Part::Background(Background::WhiteBright))
    }

    pub fn bold(self) -> Self {
        self.with(Part::Modify(Modifier::Bold))
    }

    pub fn dim(self) -> Self {
        self.with(Part::Modify(Modifier::Dim))
    }

    pub fn italic(self) -> Self {
        self.with(Part::Modify(Modifier::Italic))
    }

    pub fn underline(self) -> Self {
        self.with(Part::Modify(Modifier::Underline))
    }

    pub fn inverse(self) -> Self {
        self.with(Part::Modify(Modifier::Inverse))
    }

    pub fn hidden(self) -> Self {
        self.with(Part::Modify(Modifier::Hidden))
    }

    pub fn strikethrough(self) -> Self {
        self.with(Part::Modify(Modifier::Strikethrough))
    }

    pub fn overline(self) -> Self {
        self.with(Part::Modify(Modifier::Overline))
    }

    pub fn blink(self) -> Self {
        self.with(Part::Modify(Modifier::Blink))
    }

    pub fn fg_ansi256(self, code: u8) -> Self {
        self.with(Part::Fg256(code))
    }

    pub fn bg_ansi256(self, code: u8) -> Self {
        self.with(Part::Bg256(code))
    }

    pub fn fg_rgb(self, red: u8, green: u8, blue: u8) -> Self {
        self.with(Part::FgRgb(red, green, blue))
    }

    pub fn bg_rgb(self, red: u8, green: u8, blue: u8) -> Self {
        self.with(Part::BgRgb(red, green, blue))
    }

    pub fn opener(&self) -> String {
        let mut output = String::new();
        for part in &self.parts {
            output.push_str(&part_open_sequence(part));
        }
        output
    }

    pub fn closer(&self) -> String {
        let mut output = String::new();
        for part in self.parts.iter().rev() {
            output.push_str(&part_close_sequence(part));
        }
        output
    }

    pub fn paint(&self, text: &str) -> String {
        if !supports_level_at_least(Level::Basic) || text.is_empty() || self.parts.is_empty() {
            return text.to_string();
        }
        format!("{}{}{}", self.opener(), text, self.closer())
    }

    pub fn paint_at(&self, text: &str, level: Level) -> String {
        if level == Level::None || text.is_empty() || self.parts.is_empty() {
            return text.to_string();
        }
        let enabled = self.parts.iter().all(|part| part_supported_at(part, level));
        if !enabled {
            return text.to_string();
        }
        format!("{}{}{}", self.opener(), text, self.closer())
    }
}

fn part_open_sequence(part: &Part) -> String {
    match part {
        Part::Foreground(color) => escape(color.code()),
        Part::Background(color) => escape(color.code()),
        Part::Fg256(code) => format!("\x1b[38;5;{code}m"),
        Part::Bg256(code) => format!("\x1b[48;5;{code}m"),
        Part::FgRgb(r, g, b) => format!("\x1b[38;2;{r};{g};{b}m"),
        Part::BgRgb(r, g, b) => format!("\x1b[48;2;{r};{g};{b}m"),
        Part::Modify(modifier) => escape(modifier.open_code()),
    }
}

fn part_close_sequence(part: &Part) -> String {
    match part {
        Part::Foreground(color) => escape(color.close_code()),
        Part::Background(color) => escape(color.close_code()),
        Part::Fg256(_) => escape(39),
        Part::Bg256(_) => escape(49),
        Part::FgRgb(..) => escape(39),
        Part::BgRgb(..) => escape(49),
        Part::Modify(modifier) => escape(modifier.close_code()),
    }
}

fn part_supported_at(part: &Part, level: Level) -> bool {
    match part {
        Part::Foreground(_) | Part::Background(_) | Part::Modify(_) => level >= Level::Basic,
        Part::Fg256(_) | Part::Bg256(_) => level >= Level::Ansi256,
        Part::FgRgb(..) | Part::BgRgb(..) => level >= Level::TrueColor,
    }
}

fn escape(code: u8) -> String {
    format!("\x1b[{code}m")
}

static GLOBAL_LEVEL: AtomicU8 = AtomicU8::new(Level::TrueColor as u8);

pub fn set_level(level: Level) {
    GLOBAL_LEVEL.store(level as u8, Ordering::SeqCst);
}

pub fn current_level() -> Level {
    match GLOBAL_LEVEL.load(Ordering::SeqCst) {
        0 => Level::None,
        1 => Level::Basic,
        2 => Level::Ansi256,
        _ => Level::TrueColor,
    }
}

fn supports_level_at_least(minimum: Level) -> bool {
    current_level() >= minimum
}
