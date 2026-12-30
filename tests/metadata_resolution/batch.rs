use super::{metadata_for_node, sample_document};
use katana_markdown_model::{
    KatanaMarkdownModel, KmmDocument, KmmNodeId, MetadataDocument, TargetResolutionKind,
};

fn batch(old: &KmmDocument) -> MetadataDocument {
    let mut metadata = MetadataDocument {
        markdown_path: old.path.clone(),
        entries: Vec::new(),
    };
    for (name, index) in [
        ("duplicate", 1),
        ("exact", 0),
        ("missing", 3),
        ("moved", 2),
        ("unknown", 2),
        ("repeat", 1),
    ] {
        let mut single = metadata_for_node(name, &old.path, &old.nodes[index]);
        let mut entry = single.entries.remove(0);
        if name == "unknown" {
            entry.target.node_id = KmmNodeId("unknown".into());
            entry.target.text_fingerprint.algorithm = "other".into();
        }
        metadata.entries.push(entry);
    }
    metadata
}

#[test]
fn resolves_mixed_entries_in_input_order_and_keeps_candidate_order() {
    let old = sample_document("同じ\n同じ\n移動\n削除");
    let new = sample_document("同じ\n移動\n同じ");
    let metadata = batch(&old);
    let results = KatanaMarkdownModel::reconcile_targets(&old, &new, &metadata);
    assert!(
        results
            .iter()
            .map(|r| &r.key)
            .eq(metadata.entries.iter().map(|e| &e.key))
    );
    for i in [0, 5] {
        let TargetResolutionKind::Conflict(conflict) = &results[i].kind else {
            panic!("expected both candidates");
        };
        assert_eq!(
            conflict.candidate_node_ids,
            [new.nodes[0].id.clone(), new.nodes[2].id.clone()]
        );
    }
    assert_eq!(
        results[1].kind,
        TargetResolutionKind::Resolved {
            node_id: new.nodes[0].id.clone()
        }
    );
    assert_eq!(
        results[3].kind,
        TargetResolutionKind::Moved {
            previous_node_id: old.nodes[2].id.clone(),
            node_id: new.nodes[1].id.clone(),
        }
    );
    for (i, reason) in [(2, "target disappeared"), (4, "target unknown")] {
        let TargetResolutionKind::Unresolved(target) = &results[i].kind else {
            panic!("expected unresolved target");
        };
        assert_eq!(target.reason, reason);
    }
}
