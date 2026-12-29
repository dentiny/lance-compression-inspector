//! Compact display of Lance's native encoding descriptions; never used for ranking.

use lance_compression_estimation::{
    EncodingPlan, GeneralCompression, StructuralEncoding, ValueEncoding,
};

/// Keep distinct page summaries separate instead of merging their encodings.
pub fn summarize(encodings: &[String], plan: Option<EncodingPlan>) -> String {
    let mut summaries = Vec::new();
    for encoding in encodings {
        let summary =
            summarize_page(encoding, plan).unwrap_or_else(|| "details (--verbose)".into());
        if !summaries.contains(&summary) {
            summaries.push(summary);
        }
    }
    if summaries.is_empty() {
        "unavailable".into()
    } else {
        summaries.join("; ")
    }
}

// These names come from the pinned Lance version's Debug descriptions (both
// 2.1/2.2 `PageLayout` and 2.3 `PlanarLayout`). Unknown layouts or constructors
// fall back to the full description in --verbose.
fn summarize_page(encoding: &str, plan: Option<EncodingPlan>) -> Option<String> {
    let lines = encoding.lines().map(str::trim).collect::<Vec<_>>();
    let mut layout = None;
    let mut values = Vec::new();
    let mut codecs = Vec::new();
    let mut general = false;
    for (index, line) in lines.iter().enumerate() {
        // Lance 2.3 encodes all-null pages as an empty `NoValues {}` message,
        // which prost formats as a single `NoValues,` line without `{`.
        if line.trim_end_matches(',') == "NoValues" {
            layout.get_or_insert("constant");
            if !values.contains(&"constant") {
                values.push("constant");
            }
            continue;
        }
        if let Some(name) = line.strip_suffix(" {") {
            let value = match name {
                "PageLayout"
                | "PlanarLayout"
                | "StructuralPlane"
                | "DenseStructure"
                | "ValuePlane"
                | "DenseChunkLevels"
                | "DenseZipLevels"
                | "SparseStructuralLayer"
                | "SparseListLayer"
                | "SparseFixedSizeListLayer"
                | "SparseValiditySet"
                | "FieldEncoding"
                | "CompressiveEncoding"
                | "BufferCompression" => None,
                "MiniBlockLayout" => {
                    layout = Some("miniblock");
                    None
                }
                "FullZipLayout" => {
                    layout = Some("fullzip");
                    None
                }
                "SparseLayout" | "SparseStructure" => {
                    layout = Some("sparse");
                    None
                }
                "ConstantLayout" | "ConstantValue" => {
                    layout.get_or_insert("constant");
                    Some("constant")
                }
                "ChunkedValues" => {
                    layout.get_or_insert("miniblock");
                    None
                }
                "ZippedValues" => {
                    layout.get_or_insert("fullzip");
                    None
                }
                "IndexedValues" => {
                    layout.get_or_insert("sparse");
                    Some("dictionary")
                }
                "General" => {
                    general = true;
                    None
                }
                "Flat" => Some("flat"),
                "Variable" => Some("variable"),
                "Constant" => Some("constant"),
                "InlineBitpacking" => Some("inline-bitpacking"),
                "OutOfLineBitpacking" => Some("bitpacking"),
                "Fsst" => Some("fsst"),
                "Dictionary" => Some("dictionary"),
                "Rle" => Some("rle"),
                "FixedSizeList" => Some("fixed-size-list"),
                "PackedStruct" => Some("packed-struct"),
                "VariablePackedStruct" => Some("variable-packed-struct"),
                "ByteStreamSplit" => Some("bss"),
                "Range" => Some("range"),
                "Delta" => Some("delta"),
                "AxisDelta" => Some("axis-delta"),
                "Alp" => Some("alp"),
                _ => return None,
            };
            if let Some(value) = value
                && !values.contains(&value)
            {
                values.push(value);
            }
        }
        if *line == "dictionary: Some(" && !values.contains(&"dictionary") {
            values.push("dictionary");
        }
        if let Some(scheme) = line.strip_prefix("scheme: ") {
            let codec = match scheme.trim_end_matches(',') {
                "CompressionAlgorithmLz4" => "lz4".into(),
                "CompressionAlgorithmZstd" => {
                    let level = lines[index + 1..]
                        .iter()
                        .take_while(|line| **line != "},")
                        .position(|line| *line == "level: Some(")
                        .and_then(|offset| lines.get(index + offset + 2))
                        .and_then(|line| line.trim_end_matches(',').parse::<i32>().ok());
                    level.map_or_else(
                        || "zstd (level not recorded)".into(),
                        |level| format!("zstd:{level}"),
                    )
                }
                _ => return None,
            };
            if !codecs.contains(&codec) {
                codecs.push(codec);
            }
        }
    }
    if values.is_empty() || (general && codecs.is_empty()) {
        return None;
    }
    let mut layout = layout?.to_string();
    let mut value = values.join("+");
    let mut codec = if codecs.is_empty() {
        "none".into()
    } else {
        codecs.join("+")
    };
    if let Some(plan) = plan {
        if plan.structural == StructuralEncoding::Auto {
            layout = format!("auto({layout})");
        }
        if plan.value == ValueEncoding::Auto {
            value = format!("auto({value})");
        }
        if plan.general == GeneralCompression::Baseline {
            codec = format!("baseline({codec})");
        }
    }
    Some(format!("{layout} / {value} / {codec}"))
}
