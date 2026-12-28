//! Bidirectional Skin Projection & Skin-Parameterized Diagnostic Renderer (`csc-lens`).

#![forbid(unsafe_code)]

use csc_core::{CasingStyle, SymId, WordInterner};
use csc_infer::InferDiag;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkinId {
    /// Flagship C#-ergonomic / Clean Brace skin (`.dek`)
    DekBrace,
    /// Pythonic significant-indentation skin (`.pyk`)
    PykIndent,
    /// Rust / ML expression-oriented systems skin (`.rsk`)
    RskSystems,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    /// Default human editing view: hides compiler-inferred capabilities & strata (`Origin::Inferred`).
    LogicClean,
    /// Physics & verification overlay: renders inferred capabilities, `S0..S3` strata, and `consume` inlays.
    AuditOverlay,
}

#[must_use]
pub fn render_infer_diagnostic(diag: &InferDiag, skin: SkinId, symbols: &WordInterner) -> String {
    match diag {
        InferDiag::InferredRegionEscape {
            temp_sym,
            escaping_container,
        } => {
            let temp_wv = symbols.resolve(*temp_sym);
            let cont_wv = symbols.resolve(*escaping_container);
            let promote_id = WordInterner::default();
            let _ = promote_id;
            match skin {
                SkinId::DekBrace => format!(
                    "[CSC-E014 RegionEscape (.dek)] Loop-temporary `{}` (auto-placed in S0 scratch) cannot escape into returning `Iso` container `{}`.
  -> Fix-It: Call `{}.ExtractPayloadIso()` before storing.",
                    temp_wv.format(CasingStyle::CamelCase),
                    cont_wv.format(CasingStyle::CamelCase),
                    temp_wv.format(CasingStyle::CamelCase),
                ),
                SkinId::PykIndent => format!(
                    "[CSC-E014 RegionEscape (.pyk)] Loop-temporary `{}` (auto-placed in S0 scratch) cannot escape into returning `iso` container `{}`.
  -> Fix-It: Call `{}.extract_payload_iso()` before storing.",
                    temp_wv.format(CasingStyle::SnakeCase),
                    cont_wv.format(CasingStyle::SnakeCase),
                    temp_wv.format(CasingStyle::SnakeCase),
                ),
                SkinId::RskSystems => format!(
                    "[CSC-E014 RegionEscape (.rsk)] `{}` lives in loop-rewound S0 scratch and cannot escape into `iso` binding `{}`.
  -> Fix-It: Use `{}.extract_payload_iso()`.",
                    temp_wv.format(CasingStyle::SnakeCase),
                    cont_wv.format(CasingStyle::SnakeCase),
                    temp_wv.format(CasingStyle::SnakeCase),
                ),
            }
        }
    }
}

#[must_use]
pub fn format_symbol_for_role(sym: SymId, is_type_or_fn_dek: bool, skin: SkinId, symbols: &WordInterner) -> String {
    let wv = symbols.resolve(sym);
    match skin {
        SkinId::DekBrace => {
            if is_type_or_fn_dek {
                wv.format(CasingStyle::PascalCase)
            } else {
                wv.format(CasingStyle::CamelCase)
            }
        }
        SkinId::PykIndent | SkinId::RskSystems => wv.format(CasingStyle::SnakeCase),
    }
}
