# chalk-guru

**Chalk-style terminal string styling for Rust** — chained fg/bg colors (16 basic + bright variants, 256-color, truecolor RGB), modifiers (bold, dim, italic, underline, inverse, hidden, strikethrough, overline, blink), `{style text}` template strings, correct reverse-order close sequences and color-level detection. Zero dependencies.

## Install

```toml
[dependencies]
chalk-guru = "0.1"
```

The crate has no dependencies.

## Usage

```rust
use chalk_guru::chalk;

let message = chalk().red().bold().paint("ERROR");
let fancy = chalk().blue().bg_white().underline().paint("link");
```

Styles chain freely — close sequences are emitted in reverse open order, exactly like chalk.

## Truecolor and 256-color

```rust
let style = chalk().fg_rgb(255, 136, 0).bg_ansi256(194).paint("x");
```

## Templates

```rust
use chalk_guru::style_template;

let line = style_template("{bold.red ERROR} in {#fa0 config}: {{details}}");
```

Unknown tags stay literal; `{{ }}` and `\{` escape braces; `#abc` hex shorthand maps to truecolor.

## Color levels

`paint_at(text, level)` strips styles a terminal cannot render: basic level drops 256-color and RGB parts, `Level::None` returns plain text. The global level used by `paint()` is managed with `set_level`/`current_level`. `supports_color` implements the NO_COLOR / TERM / force detection ladder.

## What is verified

Integration tests pin exact ANSI escape sequences (basic, bright, background, modifiers, truecolor, 256-color), reverse-order closing, level filtering, template parsing with escapes and unknown tags, and detection edge cases.
