pub mod detect;
pub mod style;
pub mod template;

pub use detect::{Level, env_level, supports_color};
pub use style::{Background, Foreground, Modifier, Part, Style, chalk, current_level, set_level};
pub use template::style_template;
