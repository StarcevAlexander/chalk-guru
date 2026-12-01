#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    None = 0,
    Basic = 1,
    Ansi256 = 2,
    TrueColor = 3,
}

pub fn supports_color(env_no_color: bool, term: &str, force_override: Option<Level>) -> Level {
    if let Some(forced) = force_override {
        return forced;
    }
    if env_no_color || term.is_empty() || term == "dumb" {
        return Level::None;
    }
    if term.contains("256color") || term.contains("xterm") {
        return Level::Ansi256;
    }
    Level::Basic
}

pub fn env_level(no_color: bool, force_color: bool) -> Level {
    if no_color {
        Level::None
    } else if force_color {
        Level::TrueColor
    } else {
        Level::Basic
    }
}
