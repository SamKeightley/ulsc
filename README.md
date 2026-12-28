# Canonical Semantic Core (`csc-workspace`)

Zero-dependency, `#![forbid(unsafe_code)]` Rust production workspace implementing the **Canonical Semantic Core (CSC)** and **Multi-Skin Bidirectional Lens Architecture**.

## Crate Topology
- **`crates/csc-core`**:
  - `node.rs`: Exact 16-byte (`128-bit`) cache-line-aligned `CscNode` RVSDG flat arena (4 nodes per 64B L1d line), 32 orthogonal opcodes, and bit-packed `NodeFlags` (`Cap`, `Stratum`, `Origin`, `Purity`).
  - `symbol.rs`: Deduplicated `WordVec` symbol interner (`PascalCase` <-> `camelCase` <-> `snake_case` <-> `UPPER_SNAKE_CASE` + acronym bitmask).
  - `types.rs`: Deduplicated `TypeInterner`, Abelian dimensional `UnitVec` exponent solver, existential `@Brand` tags, and `Typestate` IDs.
  - `trivia.rs`: Anchored `TriviaSidecar` (`Doc`, `Pre`, `Inline`, `BlankBefore`, `UnitHint`, `OriginBit`) separated from semantic hashing.
  - `hash.rs` & `bcast.rs`: 64-byte aligned `BcastHeader`, 3-plane binary encoder/decoder, De Bruijn alpha-normalizer, and 4-tier Red-Green Merkle digests (`abi_hash`, `effect_hash`, `contract_hash`, `body_hash`).
- **`crates/csc-infer`**: 5-Pass Whole-Function Reference Capability (`tag < val < mut < iso`), Graded Multiplicity (`0, 1, omega`), 4-Stratum Laminar Region (`S0..S3`), and Effect-Row inference engine.
- **`crates/csc-verify`**: Second-class disjoint syntactic access-path checker (`CSC-E031`), Rank-2 `@G` pool brand confinement, Region non-escape (`CSC-E014`), and `secret` constant-time branch verification.
- **`crates/csc-lens`**: Declarative bidirectional `SkinLens` trait (`.dek`, `.pyk`, `.rsk`, `.csci` agent cones) and skin-parameterized diagnostic renderer.
- **`crates/csc-cli`**: Command-line driver (`csc check`, `csc lens`, `csc view --audit`, `csc cone`).

## Quickstart
```bash
cargo test --workspace
cargo run -p csc-cli -- demo
```
