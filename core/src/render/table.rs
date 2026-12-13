//! Tabela de duas colunas da ficha. A largura visível ignora cor.

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub struct Row {
    pub key: String,
    pub value: String,
}

pub struct Options {
    pub wrap: bool,
    pub max_col_width: Option<usize>,
    pub width: usize,
}

pub fn render(rows: &[Row], options: &Options) -> String {
    if rows.is_empty() {
        return String::new();
    }
    let key_width = rows.iter().map(|row| visible(&row.key)).max().unwrap_or(0);
    let limit = value_limit(options, key_width);
    let wrapped: Vec<Vec<String>> = rows
        .iter()
        .map(|row| split_lines(&row.value, limit))
        .collect();
    let value_width = if let Some(limit) = limit {
        limit
    } else {
        wrapped
            .iter()
            .flatten()
            .map(|line| visible(line))
            .max()
            .unwrap_or(0)
    };
    let mut out = String::new();
    out.push_str(&edge('┌', '┬', '┐', key_width, value_width));
    out.push('\n');
    for (row, lines) in rows.iter().zip(wrapped) {
        if lines.is_empty() {
            out.push_str(&body(&row.key, "", key_width, value_width));
            out.push('\n');
            continue;
        }
        for (index, line) in lines.iter().enumerate() {
            let key = if index == 0 { row.key.as_str() } else { "" };
            out.push_str(&body(key, line, key_width, value_width));
            out.push('\n');
        }
    }
    out.push_str(&edge('└', '┴', '┘', key_width, value_width));
    out
}

pub(crate) fn prompt_column_limit(options: &Options, key_width: usize) -> usize {
    let chrome = key_width + 7;
    let line = options.width.saturating_sub(chrome).max(1);
    match options.max_col_width {
        Some(max) => line.min(max.max(1)),
        None => line,
    }
}

pub(crate) fn clip_end(text: &str, limit: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if visible(&flat) <= limit {
        return flat;
    }
    const MARK: &str = "...";
    if limit <= MARK.len() {
        return flat.chars().take(limit).collect();
    }
    let keep = limit - MARK.len();
    let mut out = String::new();
    let mut used = 0usize;
    for ch in flat.chars() {
        let width = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
        if used + width > keep {
            break;
        }
        out.push(ch);
        used += width;
    }
    out.push_str(MARK);
    out
}

fn value_limit(options: &Options, key_width: usize) -> Option<usize> {
    if let Some(max) = options.max_col_width {
        return Some(max.max(1));
    }
    if options.wrap {
        let chrome = key_width + 7;
        return Some(options.width.saturating_sub(chrome).max(1));
    }
    None
}

fn edge(left: char, mid: char, right: char, key_width: usize, value_width: usize) -> String {
    format!(
        "{left}{}{mid}{}{right}",
        "─".repeat(key_width + 2),
        "─".repeat(value_width + 2)
    )
}

fn body(key: &str, value: &str, key_width: usize, value_width: usize) -> String {
    format!(
        "│ {} │ {} │",
        pad(key, key_width),
        pad(value, value_width)
    )
}

fn pad(text: &str, width: usize) -> String {
    let gap = width.saturating_sub(visible(text));
    format!("{text}{}", " ".repeat(gap))
}

fn split_lines(text: &str, limit: Option<usize>) -> Vec<String> {
    let Some(limit) = limit.filter(|limit| *limit > 0) else {
        return vec![text.to_string()];
    };
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut used = 0usize;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\n' {
            lines.push(std::mem::take(&mut current));
            used = 0;
            continue;
        }
        if ch == '\u{1b}' {
            current.push(ch);
            if chars.peek() == Some(&'[') {
                current.push(chars.next().unwrap());
                for next in chars.by_ref() {
                    current.push(next);
                    if next == 'm' {
                        break;
                    }
                }
            }
            continue;
        }
        let width = UnicodeWidthChar::width(ch).unwrap_or(0);
        if width > 0 && used > 0 && used + width > limit {
            lines.push(std::mem::take(&mut current));
            used = 0;
        }
        current.push(ch);
        used += width;
    }
    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }
    lines
}

pub(crate) fn visible(text: &str) -> usize {
    UnicodeWidthStr::width(strip_ansi(text).as_str())
}

fn strip_ansi(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for next in chars.by_ref() {
                if next == 'm' {
                    break;
                }
            }
            continue;
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(key: &str, value: &str) -> Row {
        Row {
            key: key.to_string(),
            value: value.to_string(),
        }
    }

    fn line_widths(text: &str) -> Vec<usize> {
        text.lines().map(visible).collect()
    }

    #[test]
    fn one_line_per_cell_without_wrap() {
        let text = render(
            &[row("name", "repols"), row("path", "D:\\proj\\repols")],
            &Options {
                wrap: false,
                max_col_width: None,
                width: 20,
            },
        );
        assert_eq!(text.lines().count(), 4);
        assert!(text.starts_with('┌'));
        assert!(text.contains("│ name │ repols"));
        let widths = line_widths(&text);
        assert!(widths.windows(2).all(|pair| pair[0] == pair[1]));
    }

    #[test]
    fn color_does_not_move_the_border() {
        let plain = "RED";
        let colored = format!("\u{1b}[31m{plain}\u{1b}[0m");
        let left = render(
            &[row("name", plain)],
            &Options {
                wrap: false,
                max_col_width: None,
                width: 80,
            },
        );
        let right = render(
            &[row("name", &colored)],
            &Options {
                wrap: false,
                max_col_width: None,
                width: 80,
            },
        );
        assert_eq!(line_widths(&left), line_widths(&right));
        assert!(right.contains(&colored));
    }

    #[test]
    fn a_long_line_ends_with_an_ellipsis_inside_the_limit() {
        let text = "Read AGENTS.md ".repeat(40);
        let clipped = clip_end(&text, 24);
        assert!(clipped.ends_with("..."));
        assert!(visible(&clipped) <= 24);
        assert_eq!(clip_end("short", 24), "short");
    }

    #[test]
    fn wrap_only_when_asked() {
        let value = "abcdefghijklmnopqrstuvwxyz";
        let open = render(
            &[row("name", value)],
            &Options {
                wrap: false,
                max_col_width: None,
                width: 10,
            },
        );
        assert_eq!(open.lines().count(), 3);
        assert!(open.contains(value));

        let wrapped = render(
            &[row("name", value)],
            &Options {
                wrap: false,
                max_col_width: Some(10),
                width: 80,
            },
        );
        assert!(wrapped.lines().count() > 3);
        assert!(line_widths(&wrapped).windows(2).all(|pair| pair[0] == pair[1]));
        let value_lines = wrapped
            .lines()
            .filter(|line| line.contains('│') && !line.contains("name"))
            .count();
        assert!(value_lines >= 2, "{wrapped}");
    }
}
