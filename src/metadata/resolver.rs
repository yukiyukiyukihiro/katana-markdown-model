use super::index::{FingerprintMatches, NodeIds};
use super::types::{
    ConflictedTarget, MetadataDocument, MetadataEntry, MetadataReconcileRequest,
    MetadataReconcileResult, TargetResolution, TargetResolutionKind, UnresolvedTarget,
};
use crate::{KmmDocument, KmmNode};
use std::cell::LazyCell;

pub struct MetadataResolver;

impl MetadataResolver {
    pub fn new() -> Self {
        Self
    }

    pub fn reconcile(
        &self,
        old_document: &KmmDocument,
        new_document: &KmmDocument,
        metadata: &MetadataDocument,
    ) -> Vec<TargetResolution> {
        let mut current = NodeIds::new(new_document);
        let mut previous = NodeIds::new(old_document);
        let matches = LazyCell::new(|| FingerprintMatches::new(new_document, metadata));
        metadata
            .entries
            .iter()
            .map(|entry| {
                let id = &entry.target.node_id;
                if current.contains(id) {
                    return Self::resolved(entry);
                }
                match matches.candidates(&entry.target.text_fingerprint) {
                    [node] => Self::moved(entry, node),
                    [] => Self::unresolved(entry, previous.contains(id)),
                    candidates => Self::conflict(entry, candidates),
                }
            })
            .collect()
    }

    pub fn reconcile_request(&self, request: MetadataReconcileRequest) -> MetadataReconcileResult {
        let resolutions = self.reconcile(
            &request.old_document,
            &request.new_document,
            &request.metadata,
        );
        MetadataReconcileResult {
            metadata: request.metadata,
            resolutions,
        }
    }

    fn resolved(entry: &MetadataEntry) -> TargetResolution {
        TargetResolution {
            key: entry.key.clone(),
            kind: TargetResolutionKind::Resolved {
                node_id: entry.target.node_id.clone(),
            },
        }
    }

    fn moved(entry: &MetadataEntry, node: &KmmNode) -> TargetResolution {
        TargetResolution {
            key: entry.key.clone(),
            kind: TargetResolutionKind::Moved {
                previous_node_id: entry.target.node_id.clone(),
                node_id: node.id.clone(),
            },
        }
    }

    fn conflict(entry: &MetadataEntry, nodes: &[&KmmNode]) -> TargetResolution {
        TargetResolution {
            key: entry.key.clone(),
            kind: TargetResolutionKind::Conflict(ConflictedTarget {
                previous_node_id: entry.target.node_id.clone(),
                candidate_node_ids: nodes.iter().map(|node| node.id.clone()).collect(),
                reason: "multiple fingerprint matches".to_string(),
            }),
        }
    }

    fn unresolved(entry: &MetadataEntry, old_exists: bool) -> TargetResolution {
        let reason = if old_exists {
            "target disappeared"
        } else {
            "target unknown"
        };
        TargetResolution {
            key: entry.key.clone(),
            kind: TargetResolutionKind::Unresolved(UnresolvedTarget {
                node_id: entry.target.node_id.clone(),
                reason: reason.to_string(),
            }),
        }
    }
}

impl Default for MetadataResolver {
    fn default() -> Self {
        Self::new()
    }
}
