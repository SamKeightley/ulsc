//! Milestone 2: 4-Skin Bidirectional Lens Engine & `.csci` Markov Cone Slicer (`csc-lens` v0.2).

#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use csc_core::{CasingStyle, HeaderGeometryPolicy, SymId, WordInterner};
use csc_infer::InferDiag;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SkinId {
    /// Strict k=1 LL(1) Clean C-Brace (`.bck` Freeze 0.1/0.2: `[T]`, `:=`, `<-`, `@label`, zero `;`)
    BckCleanLl1,
    /// Flagship C#-ergonomic / `<T>` Brace skin (`.dek`)
    DekBrace,
    /// Pythonic significant-indentation skin (`.pyk`)
    PykIndent,
    /// Rust / ML expression-oriented systems skin (`.rsk`)
    RskSystems,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ViewMode {
    LogicClean,
    AuditOverlay,
}

/// Schema definition summary for `MinEntropyConeSlice` (`.csci`) pruning.
#[derive(Debug, Clone)]
pub struct SchemaFieldDecl {
    pub name: SymId,
    pub ty_repr: String,
}

#[derive(Debug, Clone)]
pub struct FunctionContractSummary {
    pub fn_name: SymId,
    pub schema_name: SymId,
    pub all_schema_fields: Vec<SchemaFieldDecl>,
    pub accessed_fields: BTreeSet<SymId>,
    pub inferred_effects: Vec<SymId>,
    pub header_policy: HeaderGeometryPolicy,
}

/// Implements `MinEntropyConeSlice`:
/// 1. Prunes unread sibling schema fields (`pick` dataflow auto-slicing).
/// 2. Always expands inferred per-function `using [...]` effects even when source uses module ceilings.
#[must_use]
pub fn emit_markov_cone_csci(summary: &FunctionContractSummary, symbols: &WordInterner) -> String {
    let fn_s = symbols.resolve(summary.fn_name).format(CasingStyle::SnakeCase);
    let sch_s = symbols.resolve(summary.schema_name).format(CasingStyle::PascalCase);

    let kept_fields: Vec<String> = summary
        .all_schema_fields
        .iter()
        .filter(|f| summary.accessed_fields.contains(&f.name))
        .map(|f| format!("{} : {}", symbols.resolve(f.name).format(CasingStyle::SnakeCase), f.ty_repr))
        .collect();
    let pruned_cnt = summary.all_schema_fields.len().saturating_sub(kept_fields.len());

    let eff_list: Vec<String> = summary
        .inferred_effects
        .iter()
        .map(|&e| symbols.resolve(e).format(CasingStyle::PascalCase))
        .collect();

    format!(
        "// .csci Markov Cone (pruned {pruned_cnt} cold fields)
schema {sch_s}[@G] {{ {} }}
pub fn {fn_s}(...) using [{}]",
        kept_fields.join(", "),
        eff_list.join(", ")
    )
}

#[must_use]
pub fn render_infer_diagnostic(diag: &InferDiag, skin: SkinId, symbols: &WordInterner) -> String {
    match diag {
        InferDiag::InferredRegionEscape { temp_sym, escaping_container } => {
            let temp_wv = symbols.resolve(*temp_sym);
            let cont_wv = symbols.resolve(*escaping_container);
            match skin {
                SkinId::BckCleanLl1 => format!(
                    "[CSC-E014 RegionEscape (.bck)] S0 loop-scratch `{}` cannot escape into `iso` `{}`.
  -> Fix-It: `{}.extract_payload_iso()`",
                    temp_wv.format(CasingStyle::SnakeCase),
                    cont_wv.format(CasingStyle::SnakeCase),
                    temp_wv.format(CasingStyle::SnakeCase),
                ),
                SkinId::DekBrace => format!(
                    "[CSC-E014 RegionEscape (.dek)] Loop-temporary `{}` (S0 scratch) cannot escape into `Iso` `{}`.
  -> Fix-It: `{}.ExtractPayloadIso()`",
                    temp_wv.format(CasingStyle::CamelCase),
                    cont_wv.format(CasingStyle::CamelCase),
                    temp_wv.format(CasingStyle::CamelCase),
                ),
                SkinId::PykIndent => format!(
                    "[CSC-E014 RegionEscape (.pyk)] Loop-temporary `{}` (S0 scratch) cannot escape into `iso` `{}`.
  -> Fix-It: `{}.extract_payload_iso()`",
                    temp_wv.format(CasingStyle::SnakeCase),
                    cont_wv.format(CasingStyle::SnakeCase),
                    temp_wv.format(CasingStyle::SnakeCase),
                ),
                SkinId::RskSystems => format!(
                    "[CSC-E014 RegionEscape (.rsk)] `{}` lives in S0 scratch and cannot escape into `iso` `{}`.
  -> Fix-It: `{}.extract_payload_iso()`",
                    temp_wv.format(CasingStyle::SnakeCase),
                    cont_wv.format(CasingStyle::SnakeCase),
                    temp_wv.format(CasingStyle::SnakeCase),
                ),
            }
        }
    }
}
