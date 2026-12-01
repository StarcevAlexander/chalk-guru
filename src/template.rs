use crate::style::{Foreground, Modifier, Part, Style, chalk};

pub fn style_template(template: &str) -> String {
    let mut output = String::new();
    let mut cursor = 0;
    let bytes = template.as_bytes();
    while cursor < bytes.len() {
        match bytes[cursor] {
            b'{' if cursor + 1 < bytes.len() && bytes[cursor + 1] == b'{' => {
                output.push('{');
                cursor += 2;
            }
            b'}' if cursor + 1 < bytes.len() && bytes[cursor + 1] == b'}' => {
                output.push('}');
                cursor += 2;
            }
            b'\\' if cursor + 1 < bytes.len() && bytes[cursor + 1] == b'{' => {
                output.push('{');
                cursor += 2;
            }
            b'{' => {
                let open_end = match template[cursor + 1..].find('}') {
                    Some(offset) => cursor + 1 + offset,
                    None => {
                        output.push('{');
                        cursor += 1;
                        continue;
                    }
                };
                let head = &template[cursor + 1..open_end];
                if let Some(space) = head.find(' ')
                    && let Some(style) = parse_style_chain(&head[..space])
                {
                    output.push_str(&style.paint(&head[space + 1..]));
                    cursor = open_end + 1;
                    continue;
                }
                output.push('{');
                cursor += 1;
            }
            byte => {
                let start = cursor;
                while cursor < bytes.len()
                    && bytes[cursor] != b'{'
                    && bytes[cursor] != b'}'
                    && bytes[cursor] != b'\\'
                {
                    cursor += 1;
                }
                if cursor == start {
                    output.push(byte as char);
                    cursor += 1;
                } else {
                    output.push_str(&template[start..cursor]);
                }
            }
        }
    }
    output
}

fn parse_style_chain(chain: &str) -> Option<Style> {
    let mut style = chalk();
    let mut any = false;
    for word in chain.split('.') {
        let part = match word {
            "bold" => Part::Modify(Modifier::Bold),
            "dim" => Part::Modify(Modifier::Dim),
            "italic" => Part::Modify(Modifier::Italic),
            "underline" => Part::Modify(Modifier::Underline),
            "inverse" => Part::Modify(Modifier::Inverse),
            "hidden" => Part::Modify(Modifier::Hidden),
            "strikethrough" => Part::Modify(Modifier::Strikethrough),
            "overline" => Part::Modify(Modifier::Overline),
            "blink" => Part::Modify(Modifier::Blink),
            "black" => Part::Foreground(Foreground::Black),
            "red" => Part::Foreground(Foreground::Red),
            "green" => Part::Foreground(Foreground::Green),
            "yellow" => Part::Foreground(Foreground::Yellow),
            "blue" => Part::Foreground(Foreground::Blue),
            "magenta" => Part::Foreground(Foreground::Magenta),
            "cyan" => Part::Foreground(Foreground::Cyan),
            "white" => Part::Foreground(Foreground::White),
            "gray" | "grey" => Part::Foreground(Foreground::Gray),
            "redBright" => Part::Foreground(Foreground::RedBright),
            "greenBright" => Part::Foreground(Foreground::GreenBright),
            "yellowBright" => Part::Foreground(Foreground::YellowBright),
            "blueBright" => Part::Foreground(Foreground::BlueBright),
            "magentaBright" => Part::Foreground(Foreground::MagentaBright),
            "cyanBright" => Part::Foreground(Foreground::CyanBright),
            "whiteBright" => Part::Foreground(Foreground::WhiteBright),
            "bgBlack" => Part::Background(crate::style::Background::Black),
            "bgRed" => Part::Background(crate::style::Background::Red),
            "bgGreen" => Part::Background(crate::style::Background::Green),
            "bgYellow" => Part::Background(crate::style::Background::Yellow),
            "bgBlue" => Part::Background(crate::style::Background::Blue),
            "bgMagenta" => Part::Background(crate::style::Background::Magenta),
            "bgCyan" => Part::Background(crate::style::Background::Cyan),
            "bgWhite" => Part::Background(crate::style::Background::White),
            "bgGray" | "bgGrey" => Part::Background(crate::style::Background::Gray),
            "bgRedBright" => Part::Background(crate::style::Background::RedBright),
            "bgGreenBright" => Part::Background(crate::style::Background::GreenBright),
            "bgYellowBright" => Part::Background(crate::style::Background::YellowBright),
            "bgBlueBright" => Part::Background(crate::style::Background::BlueBright),
            "bgMagentaBright" => Part::Background(crate::style::Background::MagentaBright),
            "bgCyanBright" => Part::Background(crate::style::Background::CyanBright),
            "bgWhiteBright" => Part::Background(crate::style::Background::WhiteBright),
            hex if is_hex_color(hex) => match parse_hex_color(hex) {
                Some((r, g, b)) => Part::FgRgb(r, g, b),
                None => return None,
            },
            _ => return None,
        };
        style = style.with(part);
        any = true;
    }
    if any { Some(style) } else { None }
}

fn is_hex_color(word: &str) -> bool {
    let bytes = word.as_bytes();
    bytes.len() == 4 && bytes[0] == b'#' && bytes[1..].iter().all(|byte| byte.is_ascii_hexdigit())
}

fn parse_hex_color(word: &str) -> Option<(u8, u8, u8)> {
    let bytes = word.as_bytes();
    let r = u8::from_str_radix(std::str::from_utf8(&bytes[1..2]).ok()?, 16).ok()?;
    let g = u8::from_str_radix(std::str::from_utf8(&bytes[2..3]).ok()?, 16).ok()?;
    let b = u8::from_str_radix(std::str::from_utf8(&bytes[3..4]).ok()?, 16).ok()?;
    Some((r * 17, g * 17, b * 17))
}
