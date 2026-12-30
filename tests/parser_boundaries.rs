use katana_markdown_model::{
    HtmlBlockRole, KatanaMarkdownModel, KmmDocument, KmmNodeKind, LineColumn, MarkdownInput,
};

fn parse(input: &str) -> KmmDocument {
    KatanaMarkdownModel::parse(MarkdownInput::from_content("boundaries.md", input)).unwrap()
}

#[test]
fn rejects_missing_headers_and_separators_without_losing_text() {
    for input in [
        "|\n|---|\n",
        "|a|\n|\n",
        "|a|\r\n|\r\n",
        "English | 日本語\n\n",
        "a|b\n  \n",
        "a|b\n---||\n",
        "a|b\n---\n",
    ] {
        let doc = parse(input);
        assert!(
            matches!(doc.nodes[0].kind, KmmNodeKind::Paragraph),
            "{input:?}"
        );
        assert_eq!(
            doc.nodes[0].source.raw.text,
            input.split('\n').next().unwrap()
        );
        assert!(
            !doc.nodes
                .iter()
                .any(|n| matches!(n.kind, KmmNodeKind::Table(_)))
        );
    }
}

#[test]
fn colons_without_a_rule_do_not_override_description_lists() {
    let doc = parse("a|b\n:|:\n");
    let KmmNodeKind::DescriptionList { items } = &doc.nodes[0].kind else {
        panic!("expected description list");
    };
    assert_eq!(items[0].term, "a|b");
    assert_eq!(items[0].description, "|:");
    assert_eq!(doc.nodes[0].source.raw.text, "a|b\n:|:");
}

#[test]
fn a_lone_pipe_ends_a_table_but_empty_cells_are_preserved() {
    let doc = parse("|a|b|\n|---|:---:|\n||猫|\n|\n後続");
    let KmmNodeKind::Table(table) = &doc.nodes[0].kind else {
        panic!("expected table");
    };
    assert_eq!(table.rows.len(), 3);
    let cells = &table.rows[2].cells;
    assert_eq!(cells.len(), 2);
    assert_eq!(cells[0].text, "");
    assert_eq!(
        cells[0].source.byte_range.start,
        cells[0].source.byte_range.end
    );
    assert_eq!(cells[1].source.raw.text, "猫");
    assert_eq!(doc.nodes[1].source.raw.text, "|");
    assert_eq!(doc.nodes[2].source.raw.text, "後続");
}

#[test]
fn whitespace_outside_table_borders_is_not_a_cell() {
    let doc = parse("  | 見出し |  \r\n  | :---: |  \r\n  | 値 |  \r\n");
    let KmmNodeKind::Table(table) = &doc.nodes[0].kind else {
        panic!("expected table");
    };
    assert!(table.rows.iter().all(|row| row.cells.len() == 1));
    let cell = &table.rows[2].cells[0];
    assert_eq!(cell.source.raw.text, " 値 ");
    assert_eq!(cell.source.line_column_range.start.column, 4);
    assert_eq!(cell.source.line_column_range.end.column, 7);
}

#[test]
fn crlf_table_cell_uses_byte_offsets_and_character_columns() {
    let input = "\r\n\r\n猫|列\r\n---|---\r\n🌸|値\r\n";
    let doc = parse(input);
    let KmmNodeKind::Table(table) = &doc.nodes[0].kind else {
        panic!("expected table");
    };
    let source = &table.rows[2].cells[1].source;
    let start = input.find('値').unwrap();
    assert_eq!(source.byte_range.start, start);
    assert_eq!(source.byte_range.end, start + '値'.len_utf8());
    assert_eq!(
        source.line_column_range.start,
        LineColumn { line: 5, column: 3 }
    );
    assert_eq!(
        source.line_column_range.end,
        LineColumn { line: 5, column: 4 }
    );
    assert_eq!(source.raw.text, "値");
}

#[test]
fn html_consumes_the_first_closing_line_or_the_rest_of_the_document() {
    for tag in ["p", "div", "h1", "details"] {
        for body in ["", "\n日本語\n"] {
            let raw = format!("<{tag}>{body}</{tag}>");
            let doc = parse(&format!("{raw}\n次の段落"));
            assert_eq!(doc.nodes.len(), 2);
            assert_eq!(doc.nodes[0].source.raw.text, raw);
            assert_eq!(doc.nodes[1].source.raw.text, "次の段落");
        }
    }
    let raw = "<div>\n<a href='#'>\n<img src='x'>\n未完";
    let doc = parse(raw);
    assert_eq!(doc.nodes.len(), 1);
    assert_eq!(
        doc.nodes[0].kind,
        KmmNodeKind::HtmlBlock(HtmlBlockRole::BadgeRow)
    );
    assert_eq!(doc.nodes[0].source.raw.text, raw);
}

#[test]
fn fences_close_at_the_same_line_in_quotes_lists_and_plain_text() {
    for ending in ["", "\n```"] {
        let block = format!("```math\nx{ending}");
        for prefix in ["", "> ", "  "] {
            let raw = block
                .lines()
                .map(|line| format!("{prefix}{line}"))
                .collect::<Vec<_>>()
                .join("\n");
            let input = if prefix == "  " {
                format!("- item\n{raw}")
            } else {
                raw.clone()
            };
            let doc = parse(&input);
            let root = &doc.nodes[0];
            let code = match &root.kind {
                KmmNodeKind::BlockQuote => &root.children[0],
                KmmNodeKind::List(list) => &list.items[0].children[0],
                _ => root,
            };
            assert_eq!(code.source.raw.text, raw);
            assert_eq!(
                code.kind,
                KmmNodeKind::CodeBlock(katana_markdown_model::CodeBlockRole::Math)
            );
        }
    }
}
