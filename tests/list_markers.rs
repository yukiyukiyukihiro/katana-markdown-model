use katana_markdown_model::{
    KatanaMarkdownModel, KmmDocument, KmmNode, KmmNodeKind, MarkdownInput,
};

fn parse(source: &str) -> KmmDocument {
    KatanaMarkdownModel::parse(MarkdownInput::from_content("markers.md", source)).unwrap()
}

fn list(node: &KmmNode) -> &katana_markdown_model::ListNode {
    let KmmNodeKind::List(list) = &node.kind else {
        panic!("expected a list");
    };
    list
}

#[test]
fn list_numbers_are_bounded_before_block_classification() {
    let document = parse("000000001. a\n999999999. b\n1234567890. c\n18446744073709551616. d\n");
    let items = &list(&document.nodes[0]).items;
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].marker, "000000001.");
    assert_eq!(items[0].ordered_number, Some(1));
    assert_eq!(items[1].ordered_number, Some(999_999_999));
    assert!(matches!(document.nodes[1].kind, KmmNodeKind::Paragraph));
    assert!(matches!(document.nodes[2].kind, KmmNodeKind::Paragraph));
    assert!(
        document.nodes[2]
            .source
            .raw
            .text
            .starts_with("18446744073709551616.")
    );
}

#[test]
fn quote_and_list_share_the_same_marker_boundary() {
    let doc = parse("> 1. valid\n> 1111111111. plain\n");
    let children = &doc.nodes[0].children;
    assert_eq!(list(&children[0]).items.len(), 1);
    assert!(matches!(children[1].kind, KmmNodeKind::Paragraph));
}

#[test]
fn nested_markers_do_not_change_the_parent_kind_or_tasks() {
    let doc = parse("- [x] 親\n  1. [ ] 子\n- 次\n");
    let parent = list(&doc.nodes[0]);
    assert!(!parent.ordered);
    assert_eq!(parent.task_markers, ["[x]"]);
    let child = list(&parent.items[0].children[0]);
    assert!(child.ordered);
    assert_eq!(child.task_markers, ["[ ]"]);
    assert_eq!(child.items[0].ordered_number, Some(1));
}

#[test]
fn empty_task_does_not_slice_past_the_end_of_the_marker() {
    let doc = parse("- [x]\n");
    let item = &list(&doc.nodes[0]).items[0];
    assert_eq!(item.task_marker.as_deref(), Some("[x]"));
    assert!(item.body.is_empty());
}

#[test]
fn task_prefix_requires_a_boundary_before_utf8_content() {
    let doc = parse("- [x]日本語\n- [/] **本文**\n");
    let items = &list(&doc.nodes[0]).items;
    assert_eq!(items[0].task_marker, None);
    assert!(items[0].source.raw.text.contains("[x]日本語"));
    assert_eq!(items[1].task_marker.as_deref(), Some("[/]"));
    assert_eq!(items[1].body[0].source.raw.text, "**本文**");
}
