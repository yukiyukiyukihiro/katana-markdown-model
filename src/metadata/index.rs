use crate::{KmmDocument, KmmNode, KmmNodeId, MetadataDocument, TextFingerprint};
use std::collections::{HashMap, HashSet};
use std::slice::Iter;

pub(super) struct NodeIds<'a> {
    remaining: Iter<'a, KmmNode>,
    seen: HashSet<&'a KmmNodeId>,
}

impl<'a> NodeIds<'a> {
    pub(super) fn new(document: &'a KmmDocument) -> Self {
        Self {
            remaining: document.nodes.iter(),
            seen: HashSet::new(),
        }
    }

    pub(super) fn contains(&mut self, id: &KmmNodeId) -> bool {
        /* WHY: 先頭付近の注釈だけで済む場合は文書の残りに触れない。 */
        self.seen.contains(id)
            || self.remaining.any(|node| {
                self.seen.insert(&node.id);
                node.id == *id
            })
    }
}

pub(super) struct FingerprintMatches<'a> {
    by_key: HashMap<&'a TextFingerprint, Vec<&'a KmmNode>>,
}

impl<'a> FingerprintMatches<'a> {
    pub(super) fn new(document: &'a KmmDocument, metadata: &'a MetadataDocument) -> Self {
        /* WHY: 注釈が参照する指紋だけを保持し、競合候補は原文順に並べる。 */
        let mut by_key: HashMap<_, Vec<_>> = metadata
            .entries
            .iter()
            .map(|entry| (&entry.target.text_fingerprint, Vec::new()))
            .collect();
        for node in &document.nodes {
            if let Some(matches) = by_key.get_mut(&node.source.raw.fingerprint()) {
                matches.push(node);
            }
        }
        Self { by_key }
    }

    pub(super) fn candidates(&self, target: &TextFingerprint) -> &[&'a KmmNode] {
        &self.by_key[target]
    }
}
