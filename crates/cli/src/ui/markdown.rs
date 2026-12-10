//! Project descriptions mix HTML into their markdown, and the renderer drops
//! HTML events along with their text, so tags are stripped first. Code fences and
//! inline code are left alone: an angle bracket there is not markup.

use ratatui::text::{Line, Span, Text};

pub fn render(markdown: &str) -> Vec<Line<'static>> {
    let sanitized = sanitize(markdown);
    let text: Text = tui_markdown::from_str(&sanitized);
    text.lines.into_iter().map(own_line).collect()
}

fn own_line(line: Line<'_>) -> Line<'static> {
    let spans: Vec<Span<'static>> = line
        .spans
        .into_iter()
        .map(|s| Span::styled(s.content.into_owned(), s.style))
        .collect();
    Line::from(spans)
        .style(line.style)
        .alignment(line.alignment.unwrap_or(ratatui::layout::Alignment::Left))
}

fn sanitize(markdown: &str) -> String {
    let mut out = String::with_capacity(markdown.len());
    let mut in_fence = false;
    for line in markdown.split_inclusive('\n') {
        if line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~") {
            in_fence = !in_fence;
            out.push_str(line);
            continue;
        }
        if in_fence {
            out.push_str(line);
        } else {
            sanitize_line(line, &mut out);
        }
    }
    out
}

fn sanitize_line(line: &str, out: &mut String) {
    let mut rest = line;
    let mut in_code = false;
    while let Some(next) = rest.find(|c| c == '`' || (!in_code && (c == '<' || c == '&'))) {
        out.push_str(&rest[..next]);
        rest = &rest[next..];
        let c = rest.chars().next().expect("found char");
        if c == '`' {
            in_code = !in_code;
            out.push('`');
            rest = &rest[1..];
        } else if c == '<' {
            match tag_end(rest) {
                Some((end, is_break)) => {
                    if is_break {
                        out.push('\n');
                    }
                    rest = &rest[end..];
                }
                None => {
                    out.push('<');
                    rest = &rest[1..];
                }
            }
        } else {
            let (text, len) = decode_entity(rest);
            out.push_str(text);
            rest = &rest[len..];
        }
    }
    out.push_str(rest);
}

/// The byte length of the tag at the start of `text` and whether it is a line
/// break; `None` for a bare `<`, a comparison or a generic type.
fn tag_end(text: &str) -> Option<(usize, bool)> {
    let inner = text.strip_prefix('<')?;
    let inner = inner.strip_prefix('/').unwrap_or(inner);
    if !inner.starts_with(|c: char| c.is_ascii_alphabetic()) && !inner.starts_with('!') {
        return None;
    }
    let close = text.find('>')?;
    let name: String = text[1..close]
        .trim_start_matches('/')
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect();
    Some((close + 1, name.eq_ignore_ascii_case("br")))
}

fn decode_entity(text: &str) -> (&'static str, usize) {
    const ENTITIES: [(&str, &str); 6] = [
        ("&amp;", "&"),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&nbsp;", " "),
    ];
    for (entity, replacement) in ENTITIES {
        if text.starts_with(entity) {
            return (replacement, entity.len());
        }
    }
    ("&", 1)
}

#[cfg(test)]
mod tests {
    use super::sanitize;

    #[test]
    fn html_is_stripped_to_its_text_and_code_is_left_alone() {
        for (source, shown) in [
            ("<center><b>Sodium</b> is fast</center>", "Sodium is fast"),
            ("a<br>b", "a\nb"),
            ("badge <img src=\"x.png\"> here", "badge  here"),
            ("use `Vec<String>` here", "use `Vec<String>` here"),
            (
                "```rust\nlet x: Vec<u8> = &v;\n```\n",
                "```rust\nlet x: Vec<u8> = &v;\n```\n",
            ),
            ("1 < 2 && 3 > 2", "1 < 2 && 3 > 2"),
            ("a &amp; b &lt;ok&gt;", "a & b <ok>"),
        ] {
            assert_eq!(sanitize(source), shown);
        }
    }
}
