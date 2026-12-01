use chalk_guru::{Level, chalk, current_level, set_level, style_template, supports_color};

const TRUE: Level = Level::TrueColor;

#[test]
fn basic_foreground_colors() {
    assert_eq!(chalk().red().paint_at("foo", TRUE), "\x1b[31mfoo\x1b[39m");
    assert_eq!(chalk().green().paint_at("bar", TRUE), "\x1b[32mbar\x1b[39m");
    assert_eq!(chalk().gray().paint_at("x", TRUE), "\x1b[90mx\x1b[39m");
    assert_eq!(
        chalk().blue_bright().paint_at("x", TRUE),
        "\x1b[94mx\x1b[39m"
    );
}

#[test]
fn backgrounds_open_and_close() {
    assert_eq!(chalk().bg_blue().paint_at("x", TRUE), "\x1b[44mx\x1b[49m");
    assert_eq!(
        chalk().bg_red_bright().paint_at("x", TRUE),
        "\x1b[101mx\x1b[49m"
    );
}

#[test]
fn modifiers_wrap_in_reverse_order() {
    assert_eq!(chalk().bold().paint_at("x", TRUE), "\x1b[1mx\x1b[22m");
    assert_eq!(
        chalk().red().bold().paint_at("x", TRUE),
        "\x1b[31m\x1b[1mx\x1b[22m\x1b[39m"
    );
    assert_eq!(
        chalk().underline().italic().paint_at("x", TRUE),
        "\x1b[4m\x1b[3mx\x1b[23m\x1b[24m"
    );
    assert_eq!(
        chalk().strikethrough().paint_at("x", TRUE),
        "\x1b[9mx\x1b[29m"
    );
    assert_eq!(chalk().overline().paint_at("x", TRUE), "\x1b[53mx\x1b[55m");
}

#[test]
fn chained_color_bg_and_modifier() {
    assert_eq!(
        chalk().red().bg_blue().bold().paint_at("x", TRUE),
        "\x1b[31m\x1b[44m\x1b[1mx\x1b[22m\x1b[49m\x1b[39m"
    );
}

#[test]
fn truecolor_and_ansi256() {
    assert_eq!(
        chalk().fg_rgb(255, 136, 0).paint_at("x", TRUE),
        "\x1b[38;2;255;136;0mx\x1b[39m"
    );
    assert_eq!(
        chalk().bg_rgb(1, 2, 3).paint_at("x", TRUE),
        "\x1b[48;2;1;2;3mx\x1b[49m"
    );
    assert_eq!(
        chalk().fg_ansi256(194).paint_at("x", TRUE),
        "\x1b[38;5;194mx\x1b[39m"
    );
    assert_eq!(
        chalk().bg_ansi256(194).paint_at("x", TRUE),
        "\x1b[48;5;194mx\x1b[49m"
    );
}

#[test]
fn empty_text_is_not_styled() {
    assert_eq!(chalk().red().paint_at("", TRUE), "");
}

#[test]
fn level_none_and_mismatch_strip_styling() {
    assert_eq!(chalk().red().paint_at("x", Level::None), "x");
    assert_eq!(
        chalk().red().paint_at("x", Level::Basic),
        "\x1b[31mx\x1b[39m"
    );
    assert_eq!(chalk().fg_rgb(1, 2, 3).paint_at("x", Level::Basic), "x");
    assert_eq!(chalk().fg_ansi256(5).paint_at("x", Level::Basic), "x");
    assert_eq!(
        chalk().fg_ansi256(5).paint_at("x", Level::Ansi256),
        "\x1b[38;5;5mx\x1b[39m"
    );
}

#[test]
fn opener_and_closer_are_exposed() {
    let style = chalk().cyan().bold();
    assert_eq!(style.opener(), "\x1b[36m\x1b[1m");
    assert_eq!(style.closer(), "\x1b[22m\x1b[39m");
}

#[test]
fn template_styles_fragments() {
    assert_eq!(
        style_template("{red hello} world"),
        "\x1b[31mhello\x1b[39m world"
    );
    assert_eq!(
        style_template("{bold.red fast} and {blue.bold safe}"),
        "\x1b[1m\x1b[31mfast\x1b[39m\x1b[22m and \x1b[34m\x1b[1msafe\x1b[22m\x1b[39m"
    );
    assert_eq!(style_template("{bgYellow warn}"), "\x1b[43mwarn\x1b[49m");
    assert_eq!(
        style_template("plain {redBright fire}"),
        "plain \x1b[91mfire\x1b[39m"
    );
}

#[test]
fn template_escapes_and_unknown_tags() {
    assert_eq!(style_template("{{literal}}"), "{literal}");
    assert_eq!(style_template("\\{escaped}"), "{escaped}");
    assert_eq!(style_template("{notAColor x}"), "{notAColor x}");
    assert_eq!(style_template("{red no-close"), "{red no-close");
}

#[test]
fn template_hex_colors() {
    assert_eq!(
        style_template("{#fa0 orange}"),
        "\x1b[38;2;255;170;0morange\x1b[39m"
    );
}

#[test]
fn supports_color_detection() {
    assert_eq!(supports_color(true, "xterm-256color", None), Level::None);
    assert_eq!(supports_color(false, "dumb", None), Level::None);
    assert_eq!(supports_color(false, "", None), Level::None);
    assert_eq!(
        supports_color(false, "xterm-256color", None),
        Level::Ansi256
    );
    assert_eq!(supports_color(false, "vt100", None), Level::Basic);
    assert_eq!(
        supports_color(true, "vt100", Some(Level::TrueColor)),
        Level::TrueColor
    );
}

#[test]
fn set_and_read_global_level() {
    set_level(Level::None);
    assert_eq!(current_level(), Level::None);
    set_level(Level::TrueColor);
    assert_eq!(current_level(), Level::TrueColor);
}
