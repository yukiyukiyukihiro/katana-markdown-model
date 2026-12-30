use crate::{CodeBlockRole, DescriptionItem, DiagramKind, HeadingNode, HtmlBlockRole, KmmNodeKind};

const MAX_HEADING_LEVEL: usize = 6;

pub(crate) struct BlockParser;

impl BlockParser {
    pub(crate) fn heading(line: &str) -> Option<KmmNodeKind> {
        let hashes = line.chars().take_while(|it| *it == '#').count();
        if !(1..=MAX_HEADING_LEVEL).contains(&hashes) || !line[hashes..].starts_with(' ') {
            return None;
        }
        Some(KmmNodeKind::Heading(HeadingNode {
            level: hashes as u8,
            text: line[hashes + 1..].trim().to_string(),
        }))
    }

    pub(crate) fn code_block_role(fence: &str) -> CodeBlockRole {
        let language = fence.trim_start_matches("```").trim();
        match language.to_ascii_lowercase().as_str() {
            "mermaid" => CodeBlockRole::Diagram {
                kind: DiagramKind::Mermaid,
            },
            "drawio" | "draw.io" => CodeBlockRole::Diagram {
                kind: DiagramKind::DrawIo,
            },
            "plantuml" | "puml" => CodeBlockRole::Diagram {
                kind: DiagramKind::PlantUml,
            },
            "math" => CodeBlockRole::Math,
            "" => CodeBlockRole::Plain { language: None },
            value => CodeBlockRole::Plain {
                language: Some(value.to_string()),
            },
        }
    }

    pub(crate) fn html_role(raw: &str) -> HtmlBlockRole {
        if raw.contains("<img") && raw.contains("<a ") {
            return HtmlBlockRole::BadgeRow;
        }
        if raw.contains("align=\"center\"") || raw.contains("<center") {
            return HtmlBlockRole::Centered;
        }
        HtmlBlockRole::Generic
    }

    pub(crate) fn alert_label(first: &str) -> Option<String> {
        let first = first.trim_start_matches('>').trim();
        if let Some(label) = first.strip_prefix("[!").and_then(|it| it.strip_suffix(']')) {
            return Some(label.to_ascii_uppercase());
        }
        let legacy = first.trim_matches('*').to_ascii_uppercase();
        matches!(
            legacy.as_str(),
            "NOTE" | "TIP" | "IMPORTANT" | "WARNING" | "CAUTION"
        )
        .then_some(legacy)
    }

    pub(crate) fn description_item(term: &str, description: &str) -> DescriptionItem {
        DescriptionItem {
            term: term.trim().to_string(),
            description: description
                .trim()
                .trim_start_matches(':')
                .trim()
                .to_string(),
        }
    }

    pub(crate) fn fence_len<'a>(lines: impl Iterator<Item = &'a str>) -> usize {
        let mut length = 1;
        for text in lines.skip(1) {
            length += 1;
            if text.trim_start().starts_with("```") {
                break;
            }
        }
        length
    }
}
