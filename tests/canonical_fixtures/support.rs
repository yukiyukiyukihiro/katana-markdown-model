use katana_markdown_model::{
    CodeBlockRole, DiagramKind, KatanaMarkdownModel, KmmDocument, KmmNode, KmmNodeKind,
    MarkdownInput,
};

pub(super) fn canonical_document(path: &str, source: &str) -> KmmDocument {
    KatanaMarkdownModel::parse(MarkdownInput::from_content(path, source))
        .expect("canonical fixture must parse")
}

pub(super) fn nodes(document: &KmmDocument) -> Vec<&KmmNode> {
    document
        .nodes
        .iter()
        .flat_map(|node| std::iter::once(node).chain(node.children.iter()))
        .collect()
}

pub(super) fn assert_source_contract(document: &KmmDocument) {
    assert_eq!(document.fingerprint.algorithm, "sha256");
    for node in nodes(document) {
        assert!(!node.id.0.is_empty());
        assert!(node.source.byte_range.start < node.source.byte_range.end);
        assert!(node.source.line_column_range.start.line >= 1);
        assert!(!node.source.raw.text.is_empty());
        assert_eq!(node.source.raw.fingerprint().algorithm, "sha256");
        assert_eq!(node.source.raw.fingerprint().value.len(), 64);
    }
}

pub(super) fn assert_heading_exists(document: &KmmDocument, expected: &str) {
    assert!(nodes(document).iter().any(|node| {
        matches!(&node.kind, KmmNodeKind::Heading(heading) if heading.text.contains(expected))
    }));
}

pub(super) fn has_node(document: &KmmDocument, predicate: impl Fn(&KmmNodeKind) -> bool) -> bool {
    nodes(document).iter().any(|node| predicate(&node.kind))
}

pub(super) fn assert_diagram_exists(document: &KmmDocument, expected: DiagramKind) {
    assert!(nodes(document).iter().any(|node| {
        matches!(&node.kind, KmmNodeKind::CodeBlock(CodeBlockRole::Diagram { kind }) if *kind == expected)
    }));
}

pub(super) fn alert_labels(document: &KmmDocument) -> Vec<String> {
    nodes(document)
        .iter()
        .filter_map(|node| match &node.kind {
            KmmNodeKind::Alert { label } => Some(label.clone()),
            _ => None,
        })
        .collect()
}
