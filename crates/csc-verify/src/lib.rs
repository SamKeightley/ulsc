//! Disjoint Syntactic Access-Path Exclusivity & Second-Class Projection Verifier (`csc-verify`).

#![forbid(unsafe_code)]

use csc_core::{Cap, SymId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathStep {
    Field(SymId),
    WildcardIndex,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessPath {
    pub root: SymId,
    pub steps: Vec<PathStep>,
}

impl AccessPath {
    #[must_use]
    pub fn overlaps(&self, other: &Self) -> bool {
        if self.root != other.root {
            return false;
        }
        for (a, b) in self.steps.iter().zip(other.steps.iter()) {
            match (a, b) {
                (PathStep::WildcardIndex, _) | (_, PathStep::WildcardIndex) => {}
                (PathStep::Field(fa), PathStep::Field(fb)) if fa == fb => {}
                _ => return false,
            }
        }
        true
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallArgProjection {
    pub cap: Cap,
    pub path: Option<AccessPath>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AliasConflict {
    pub arg_i: usize,
    pub arg_j: usize,
    pub root: SymId,
}

/// Checks pairwise disjointness of `Mut` (`inout`) and `Iso` projections in O(A^2 * D) time
/// with zero lifetime annotations (`'a`) and zero control-flow loan graphs!
pub fn check_call_disjointness(args: &[CallArgProjection]) -> Result<(), AliasConflict> {
    for i in 0..args.len() {
        for j in (i + 1)..args.len() {
            let exclusive_i = matches!(args[i].cap, Cap::Mut | Cap::Iso);
            let exclusive_j = matches!(args[j].cap, Cap::Mut | Cap::Iso);
            if exclusive_i || exclusive_j {
                if let (Some(pi), Some(pj)) = (&args[i].path, &args[j].path) {
                    if pi.overlaps(pj) {
                        return Err(AliasConflict {
                            arg_i: i,
                            arg_j: j,
                            root: pi.root,
                        });
                    }
                }
            }
        }
    }
    Ok(())
}
