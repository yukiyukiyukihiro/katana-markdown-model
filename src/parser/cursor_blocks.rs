use super::block::BlockParser;
use super::engine::ParserCursor;
use super::list::ListBlockParser;
use super::list_syntax::list_marker;
use super::table::TableParser;
use crate::{FootnoteDefinitionNode, KmmNodeKind};

impl ParserCursor<'_> {
    pub(super) fn code_block(&mut self) -> KmmNodeKind {
        let role = BlockParser::code_block_role(self.current().text);
        let lines = &self.index.lines()[self.line..];
        self.line += BlockParser::fence_len(lines.iter().map(|line| line.text));
        KmmNodeKind::CodeBlock(role)
    }

    pub(super) fn html_block(&mut self) -> KmmNodeKind {
        let start = self.line;
        while self.line < self.index.lines().len() {
            let text = self.current().text;
            self.line += 1;
            if Self::html_closed(text) {
                break;
            }
        }
        let raw = self.index.raw_lines(start, self.line);
        KmmNodeKind::HtmlBlock(BlockParser::html_role(raw))
    }

    pub(super) fn table(&mut self) -> KmmNodeKind {
        let mut rows = Vec::new();
        while self.line < self.index.lines().len() && TableParser::is_row(self.current().text) {
            let line = self.current();
            rows.push(TableParser::table_row(
                line.text,
                line.start,
                |start, end| self.index.source_span_for_byte_range(start, end),
            ));
            self.line += 1;
        }
        KmmNodeKind::Table(TableParser::table_node(rows))
    }

    pub(super) fn block_quote(&mut self) -> KmmNodeKind {
        let label = BlockParser::alert_label(self.current().text);
        while self.line < self.index.lines().len()
            && self.current().text.trim_start().starts_with('>')
        {
            self.line += 1;
        }
        label
            .map(|label| KmmNodeKind::Alert { label })
            .unwrap_or(KmmNodeKind::BlockQuote)
    }

    pub(super) fn description_list(&mut self) -> KmmNodeKind {
        let mut items = Vec::new();
        while self.line + 1 < self.index.lines().len() && self.next_line_starts_description() {
            items.push(BlockParser::description_item(
                self.current().text,
                self.index.lines()[self.line + 1].text,
            ));
            self.line += 2;
            self.skip_description_gap();
        }
        KmmNodeKind::DescriptionList { items }
    }

    pub(super) fn list(&mut self) -> KmmNodeKind {
        let start = self.line;
        while self.line < self.index.lines().len()
            && self.belongs_to_list_block(self.current().text)
        {
            self.line += 1;
        }
        let lines = &self.index.lines()[start..self.line];
        KmmNodeKind::List(ListBlockParser::new(self.index).parse(lines))
    }

    pub(super) fn paragraph(&mut self) -> KmmNodeKind {
        self.line += 1;
        KmmNodeKind::Paragraph
    }

    pub(super) fn footnote_definition(&mut self) -> KmmNodeKind {
        let text = self.current().text.trim_start();
        let label_end = text.find("]:").expect("footnote definition is prechecked");
        let label = text[2..label_end].to_string();
        let body = text[label_end + 2..].trim().to_string();
        self.line += 1;
        KmmNodeKind::FootnoteDefinition(FootnoteDefinitionNode { label, text: body })
    }

    pub(super) fn is_table_start(&self) -> bool {
        self.line + 1 < self.index.lines().len()
            && TableParser::is_row(self.current().text)
            && TableParser::table_separator(self.index.lines()[self.line + 1].text)
    }

    pub(super) fn is_description_start(&self) -> bool {
        self.line + 1 < self.index.lines().len() && self.next_line_starts_description()
    }

    pub(super) fn is_footnote_definition(&self) -> bool {
        let trimmed = self.current().text.trim_start();
        trimmed.starts_with("[^") && trimmed.contains("]:")
    }

    pub(super) fn is_html_start(&self, line: &str) -> bool {
        let trimmed = line.trim_start();
        trimmed.starts_with("<p")
            || trimmed.starts_with("<h1")
            || trimmed.starts_with("<details")
            || trimmed.starts_with("<div")
    }

    fn skip_description_gap(&mut self) {
        if self.line + 2 >= self.index.lines().len() || !self.current().text.trim().is_empty() {
            return;
        }
        if self.index.lines()[self.line + 2]
            .text
            .trim_start()
            .starts_with(':')
        {
            self.line += 1;
        }
    }

    fn next_line_starts_description(&self) -> bool {
        self.index.lines()[self.line + 1]
            .text
            .trim_start()
            .starts_with(':')
    }

    fn html_closed(raw: &str) -> bool {
        raw.contains("</p>")
            || raw.contains("</h1>")
            || raw.contains("</details>")
            || raw.contains("</div>")
    }

    fn belongs_to_list_block(&self, text: &str) -> bool {
        if list_marker(text).is_some() {
            return true;
        }
        if text.trim().is_empty() {
            return self.line + 1 < self.index.lines().len()
                && self.index.lines()[self.line + 1].text.starts_with("  ");
        }
        text.starts_with("  ")
    }
}
