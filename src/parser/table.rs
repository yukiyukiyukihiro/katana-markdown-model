use crate::{SourceSpan, TableAlignment, TableCell, TableNode, TableRow};
use std::ops::Range;

pub(crate) struct TableParser;

impl TableParser {
    pub(crate) fn table_node(rows: Vec<TableRow>) -> TableNode {
        let alignments = rows
            .get(1)
            .map(|row| row.cells.iter().map(|cell| alignment(&cell.text)).collect())
            .unwrap_or_default();
        TableNode { alignments, rows }
    }

    pub(crate) fn table_row(
        line: &str,
        line_start: usize,
        cell_span: impl Fn(usize, usize) -> SourceSpan,
    ) -> TableRow {
        TableRow {
            cells: cell_ranges(line)
                .map(|range| {
                    let text = line[range.start..range.end].trim().to_string();
                    TableCell {
                        text,
                        source: cell_span(line_start + range.start, line_start + range.end),
                    }
                })
                .collect(),
        }
    }

    pub(crate) fn is_row(line: &str) -> bool {
        line.contains('|') && line.trim() != "|"
    }

    pub(crate) fn table_separator(line: &str) -> bool {
        Self::is_row(line)
            && cell_ranges(line).all(|range| {
                let cell = line[range].trim();
                let cell = cell.strip_prefix(':').unwrap_or(cell);
                let rule = cell.strip_suffix(':').unwrap_or(cell);
                !rule.is_empty() && rule.bytes().all(|ch| ch == b'-')
            })
    }
}

fn cell_ranges(line: &str) -> impl Iterator<Item = Range<usize>> {
    let line = line.strip_suffix('\r').unwrap_or(line);
    let mut start = line
        .trim_start()
        .strip_prefix('|')
        .map_or(0, |rest| line.len() - rest.len());
    let content = &line[start..];
    let content = content.trim_end().strip_suffix('|').unwrap_or(content);
    content.split('|').map(move |cell| {
        let end = start + cell.len();
        let range = start..end;
        start = end + 1;
        range
    })
}

fn alignment(cell: &str) -> TableAlignment {
    match (cell.starts_with(':'), cell.ends_with(':')) {
        (true, true) => TableAlignment::Center,
        (true, false) => TableAlignment::Left,
        (false, true) => TableAlignment::Right,
        (false, false) => TableAlignment::Unspecified,
    }
}
