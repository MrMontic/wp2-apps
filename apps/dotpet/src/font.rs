//! Clean Nothing / CMF 5x7 pixel & dot-matrix font (ASCII + full Russian Cyrillic).
//! Eliminates clunky chunky stock bitmap text so every screen feels like authentic Nothing OS.

use cmf_wp2_ui::Surface;

/// 5x7 bitmap glyph (5 bits wide, MSB = bit 4, 7 rows top to bottom).
fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch {
        // Digits
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],

        // Latin uppercase
        'A' | 'А' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' | 'В' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' | 'С' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        'E' | 'Е' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' | 'Н' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        'K' | 'К' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' | 'М' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' | 'О' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' | 'Р' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' | 'Т' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' | 'Х' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],

        // Russian Cyrillic unique letters (uppercase)
        'Б' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b11110],
        'Г' => [0b11111, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000],
        'Д' => [0b00110, 0b01010, 0b01010, 0b01010, 0b01010, 0b11111, 0b10001],
        'Ё' => [0b01010, 0b00000, 0b11111, 0b10000, 0b11110, 0b10000, 0b11111],
        'Ж' => [0b10101, 0b10101, 0b01110, 0b00100, 0b01110, 0b10101, 0b10101],
        'З' => [0b01110, 0b10001, 0b00001, 0b00110, 0b00001, 0b10001, 0b01110],
        'И' => [0b10001, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b10001],
        'Й' => [0b01110, 0b00000, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001],
        'Л' => [0b00111, 0b01001, 0b01001, 0b01001, 0b01001, 0b01001, 0b10001],
        'П' => [0b11111, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001],
        'У' => [0b10001, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        'Ф' => [0b00100, 0b01110, 0b10101, 0b10101, 0b01110, 0b00100, 0b00100],
        'Ц' => [0b10010, 0b10010, 0b10010, 0b10010, 0b10010, 0b11111, 0b00001],
        'Ч' => [0b10001, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b00001],
        'Ш' => [0b10101, 0b10101, 0b10101, 0b10101, 0b10101, 0b10101, 0b11111],
        'Щ' => [0b10100, 0b10100, 0b10100, 0b10100, 0b10100, 0b11111, 0b00001],
        'Ъ' => [0b11000, 0b01000, 0b01000, 0b01110, 0b01001, 0b01001, 0b01110],
        'Ы' => [0b10001, 0b10001, 0b10001, 0b11101, 0b10011, 0b10011, 0b11101],
        'Ь' => [0b10000, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b11110],
        'Э' => [0b01110, 0b10001, 0b00001, 0b00111, 0b00001, 0b10001, 0b01110],
        'Ю' => [0b10010, 0b10101, 0b10101, 0b11101, 0b10101, 0b10101, 0b10010],
        'Я' => [0b01111, 0b10001, 0b10001, 0b01111, 0b00101, 0b01001, 0b10001],

        // Symbols
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100],
        ',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100, 0b01000],
        ':' => [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000],
        '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        '%' => [0b11001, 0b11010, 0b00100, 0b00100, 0b01011, 0b10011, 0b00000],
        '/' => [0b00001, 0b00010, 0b00100, 0b00100, 0b01000, 0b10000, 0b00000],
        '<' => [0b00010, 0b00100, 0b01000, 0b10000, 0b01000, 0b00100, 0b00010],
        '>' => [0b01000, 0b00100, 0b00010, 0b00001, 0b00010, 0b00100, 0b01000],
        '(' => [0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010],
        ')' => [0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000],
        '*' => [0b00000, 0b00100, 0b10101, 0b01110, 0b10101, 0b00100, 0b00000],
        _ => [0; 7],
    }
}

#[inline]
fn to_upper(c: char) -> char {
    match c {
        'a'..='z' => ((c as u8) - 32) as char,
        'а'..='я' => char::from_u32((c as u32) - 32).unwrap_or(c),
        'ё' => 'Ё',
        _ => c,
    }
}

/// Measure pixel width of text rendered with `step` and `char_gap`.
pub fn text_width(text: &str, step: i32, gap: i32) -> i32 {
    let mut n = 0i32;
    for _ in text.chars() {
        n += 1;
    }
    if n == 0 {
        return 0;
    }
    n * (5 * step) + (n - 1) * gap
}

/// Draw crisp Nothing-style text at `(x, y)` (top-left).
/// - `dot_style = true`: discrete LED dots (`dot = step - 1`) — iconic Nothing dot-matrix look!
/// - `dot_style = false`: crisp solid clean sans-pixel font (`dot = step`) — ultra-readable for UI labels!
pub fn draw_text<S: Surface>(
    s: &mut S,
    x: i32,
    y: i32,
    text: &str,
    step: i32,
    gap: i32,
    col: u16,
    dot_style: bool,
) {
    let dot = if dot_style { (step - 1).max(1) } else { step };
    let mut cx = x;
    for ch in text.chars() {
        let up = to_upper(ch);
        if up != ' ' {
            let g = glyph_5x7(up);
            for (ry, &bits) in g.iter().enumerate() {
                if bits == 0 {
                    continue;
                }
                let py = y + ry as i32 * step;
                if !dot_style {
                    // Merge horizontal pixel runs into 1 rect for speed!
                    let mut rx = 0;
                    while rx < 5 {
                        if (bits & (1 << (4 - rx))) != 0 {
                            let start = rx;
                            while rx < 5 && (bits & (1 << (4 - rx))) != 0 {
                                rx += 1;
                            }
                            s.rect(cx + start * step, py, (rx - start) * step, dot, col);
                        } else {
                            rx += 1;
                        }
                    }
                } else {
                    for rx in 0..5 {
                        if (bits & (1 << (4 - rx))) != 0 {
                            s.rect(cx + rx * step, py, dot, dot, col);
                        }
                    }
                }
            }
        }
        cx += 5 * step + gap;
    }
}

/// Draw centered crisp Nothing-style text.
pub fn draw_text_center<S: Surface>(
    s: &mut S,
    cx: i32,
    y: i32,
    text: &str,
    step: i32,
    gap: i32,
    col: u16,
    dot_style: bool,
) {
    let w = text_width(text, step, gap);
    draw_text(s, cx - w / 2, y, text, step, gap, col, dot_style);
}

/// Draw right-aligned crisp Nothing-style text.
pub fn draw_text_right<S: Surface>(
    s: &mut S,
    rx: i32,
    y: i32,
    text: &str,
    step: i32,
    gap: i32,
    col: u16,
    dot_style: bool,
) {
    let w = text_width(text, step, gap);
    draw_text(s, rx - w, y, text, step, gap, col, dot_style);
}

/// Format an unsigned integer into a stack buffer.
pub fn fmt_u32(mut n: u32, buf: &mut [u8; 12]) -> &str {
    if n == 0 {
        buf[0] = b'0';
        return "0";
    }
    let mut i = 12;
    while n > 0 && i > 0 {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    core::str::from_utf8(&buf[i..]).unwrap_or("0")
}

/// Format `LV.X` cleanly.
pub fn fmt_lv(lv: u16, buf: &mut [u8; 8]) -> &str {
    buf[0] = b'L';
    buf[1] = b'V';
    buf[2] = b'.';
    let mut len = 3;
    if lv >= 10 {
        buf[len] = b'0' + ((lv / 10) % 10) as u8;
        len += 1;
    }
    buf[len] = b'0' + (lv % 10) as u8;
    len += 1;
    core::str::from_utf8(&buf[..len]).unwrap_or("LV.1")
}
