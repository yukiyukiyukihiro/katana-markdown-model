use crate::{ByteRange, LineColumn, LineColumnRange, RawSnippet, SourceSpan};

pub(super) struct SourceLine<'a> {
    pub start: usize,
    pub end: usize,
    pub text: &'a str,
}

pub(super) struct LineIndex<'a> {
    source: &'a str,
    lines: Vec<SourceLine<'a>>,
}

impl<'a> LineIndex<'a> {
    pub fn new(source: &'a str) -> Self {
        let mut lines = Vec::new();
        let mut offset = 0;
        for segment in source.split_inclusive('\n') {
            let text = segment.trim_end_matches('\n');
            let end = offset + text.len();
            lines.push(SourceLine {
                start: offset,
                end,
                text,
            });
            offset += segment.len();
        }
        if source.is_empty() {
            lines.push(SourceLine {
                start: 0,
                end: 0,
                text: "",
            });
        }
        Self { source, lines }
    }

    pub fn lines(&self) -> &[SourceLine<'a>] {
        &self.lines
    }

    pub fn raw_lines(&self, start: usize, end: usize) -> &str {
        &self.source[self.lines[start].start..self.lines[end - 1].end]
    }

    pub fn source_span(&self, start: usize, end: usize) -> SourceSpan {
        self.source_span_for_byte_range(self.lines[start].start, self.lines[end - 1].end)
    }

    pub fn source_span_for_byte_range(&self, start_offset: usize, end_offset: usize) -> SourceSpan {
        let start = self.line_column(start_offset);
        let end = self.line_column(end_offset);
        SourceSpan {
            byte_range: ByteRange {
                start: start_offset,
                end: end_offset,
            },
            line_column_range: LineColumnRange { start, end },
            raw: RawSnippet::new(&self.source[start_offset..end_offset]),
        }
    }

    fn line_column(&self, offset: usize) -> LineColumn {
        let number = self.lines.partition_point(|line| line.start <= offset);
        let line = &self.lines[number - 1];
        LineColumn {
            line: number,
            column: source_column(line.text, offset - line.start),
        }
    }
}

fn source_column(line: &str, byte_offset: usize) -> usize {
    line[..byte_offset].chars().count() + 1
}
