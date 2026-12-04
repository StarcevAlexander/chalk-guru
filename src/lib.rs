//! Chalk-style ANSI styling: composable `Style`s with foreground,
//! background and modifiers, terminal color-level detection and template
//! literals.
//!
//! ```rust
//! use chalk_guru::chalk;
//!
//! let badge = chalk().red().bold().paint("alert");
//! assert!(badge.contains("alert"));
//! assert!(chalk().is_plain());
//! ```

pub mod detect;
pub mod style;
pub mod template;

pub use detect::{Level, env_level, supports_color};
pub use style::{Background, Foreground, Modifier, Part, Style, chalk, current_level, set_level};
pub use template::style_template;
