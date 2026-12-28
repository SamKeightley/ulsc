//! Canonical Semantic Core (`csc-core`).
//!
//! Strictly `#![forbid(unsafe_code)]` and zero-dependency. Stores semantic truth in
//! contiguous SoA/index-addressed arenas completely decoupled from concrete surface syntax.

#![forbid(unsafe_code)]

pub mod bcast;
pub mod hash;
pub mod node;
pub mod symbol;
pub mod trivia;
pub mod types;

pub use bcast::{BcastArtifact, BcastHeader, FourTierDigests, BCAST_MAGIC};
pub use node::{Cap, CscArena, CscNode, Multiplicity, NodeFlags, NodeId, Opcode, Origin, Stratum};
pub use symbol::{AcronymMask, CasingStyle, SymId, WordInterner, WordVec};
pub use trivia::{NodeTrivia, TriviaSidecar, UnitDisplayHint};
pub use types::{CoreType, LayoutKind, TypeId, TypeInterner, UnitVec};
