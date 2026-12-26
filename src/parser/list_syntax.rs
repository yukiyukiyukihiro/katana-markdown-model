use super::line_index::SourceLine;

const MAX_ORDERED_DIGITS: usize = 9;
const RADIX: usize = 10;

pub(super) struct ListMarker<'a> {
    pub(super) indent: usize,
    pub(super) marker: &'a str,
    pub(super) ordered_number: Option<usize>,
    pub(super) body_start: usize,
}

pub(super) fn list_marker(line: &str) -> Option<ListMarker<'_>> {
    let indent = leading_spaces(line);
    let (marker, _) = line[indent..].split_once(' ')?;
    let ordered_number = match marker {
        "-" => None,
        _ => Some(ordered_value(marker.strip_suffix('.')?)?),
    };
    Some(ListMarker {
        indent,
        marker,
        ordered_number,
        body_start: indent + marker.len() + 1,
    })
}

fn ordered_value(digits: &str) -> Option<usize> {
    if !(1..=MAX_ORDERED_DIGITS).contains(&digits.len()) {
        return None;
    }
    /* WHY: CommonMark の桁数上限で、32ビット環境でも数値が収まる。 */
    digits.bytes().try_fold(0, |value, digit| {
        if !digit.is_ascii_digit() {
            return None;
        }
        Some(value * RADIX + usize::from(digit - b'0'))
    })
}

pub(super) fn next_item_offset(lines: &[SourceLine], start: usize, base_indent: usize) -> usize {
    lines[start..]
        .iter()
        .position(|line| list_marker(&line.text).is_some_and(|marker| marker.indent == base_indent))
        .map(|relative| start + relative)
        .unwrap_or(lines.len())
}

pub(super) fn nested_list_end(
    lines: &[SourceLine],
    start: usize,
    nested_indent: usize,
    base_indent: usize,
) -> usize {
    lines[start..]
        .iter()
        .position(|line| {
            line.text.trim().is_empty()
                || list_marker(&line.text).is_some_and(|marker| marker.indent < nested_indent)
                || leading_spaces(&line.text) <= base_indent
        })
        .map(|relative| start + relative)
        .unwrap_or(lines.len())
}

pub(super) fn task_and_body(raw: &str) -> (Option<String>, usize) {
    for marker in ["[x]", "[ ]", "[-]", "[/]"] {
        let Some(rest) = raw.strip_prefix(marker) else {
            continue;
        };
        if rest.is_empty() {
            return (Some(marker.to_owned()), marker.len());
        }
        if rest.starts_with([' ', '\t']) {
            return (Some(marker.to_owned()), marker.len() + 1);
        }
    }
    (None, 0)
}

fn leading_spaces(line: &str) -> usize {
    line.chars().take_while(|it| *it == ' ').count()
}
