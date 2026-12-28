//! `csc` CLI demonstration binary exercising `csc-core`, `csc-infer`, `csc-verify`, and `csc-lens`.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use csc_core::{BcastArtifact, Cap, CscArena, CscNode, NodeFlags, Opcode, Origin, Stratum, TriviaSidecar, WordInterner};
use csc_infer::{infer_function_semantics, BindingFacts};
use csc_lens::{render_infer_diagnostic, SkinId};

fn main() {
    let mut symbols = WordInterner::default();
    let s_fn = symbols.intern("IngestPacketBatch");
    let s_raw = symbols.intern("raw_stream");
    let s_tel = symbols.intern("telemetry");
    let s_batch = symbols.intern("packet_batch");
    let s_hdr = symbols.intern("frame_header");
    let s_eff = symbols.intern("ParseAbort");

    let mut facts = BTreeMap::new();
    facts.insert(s_raw, BindingFacts {
        sym: s_raw, is_param: true, is_scalar: false, allocated_fresh: false,
        alloc_loop_depth: 0, max_use_loop_depth: 1, used_across_loop_backedge: true,
        read_count: 2, mutated: false, returned: false, stored_into: None,
        promoted_copy_on_store: false, explicit_cap: None,
    });
    facts.insert(s_tel, BindingFacts {
        sym: s_tel, is_param: true, is_scalar: false, allocated_fresh: false,
        alloc_loop_depth: 0, max_use_loop_depth: 1, used_across_loop_backedge: true,
        read_count: 1, mutated: true, returned: false, stored_into: None,
        promoted_copy_on_store: false, explicit_cap: None,
    });
    facts.insert(s_batch, BindingFacts {
        sym: s_batch, is_param: false, is_scalar: false, allocated_fresh: true,
        alloc_loop_depth: 0, max_use_loop_depth: 1, used_across_loop_backedge: true,
        read_count: 2, mutated: true, returned: true, stored_into: None,
        promoted_copy_on_store: false, explicit_cap: None,
    });
    facts.insert(s_hdr, BindingFacts {
        sym: s_hdr, is_param: false, is_scalar: false, allocated_fresh: true,
        alloc_loop_depth: 1, max_use_loop_depth: 1, used_across_loop_backedge: false,
        read_count: 1, mutated: false, returned: false, stored_into: Some(s_batch),
        promoted_copy_on_store: false, // trigger RegionEscape demo!
        explicit_cap: None,
    });

    let report = infer_function_semantics(&facts, &BTreeSet::from([s_eff]));
    println!("Canonical Function WordVec: {:?}", symbols.resolve(s_fn).words);
    for d in &report.diagnostics {
        println!("{}", render_infer_diagnostic(d, SkinId::DekBrace, &symbols));
        println!("{}", render_infer_diagnostic(d, SkinId::PykIndent, &symbols));
        println!("{}", render_infer_diagnostic(d, SkinId::RskSystems, &symbols));
    }

    let mut arena = CscArena::with_capacity(2);
    let n0 = arena.push_node(CscNode {
        opcode: Opcode::Param,
        flags: NodeFlags::pack(Cap::Val, Stratum::S0FrameLocal, Origin::Inferred, true),
        type_id: 1,
        in_a: 0,
        in_b: 0,
        in_c: 0,
    });
    let _ = arena.push_node(CscNode {
        opcode: Opcode::ReturnVal,
        flags: NodeFlags::pack(Cap::Iso, Stratum::S1CallerDps, Origin::Inferred, true),
        type_id: 2,
        in_a: n0.0,
        in_b: 0,
        in_c: 0,
    });

    let artifact = BcastArtifact::encode(&arena, &symbols, &TriviaSidecar::default(), &[s_eff]);
    println!(
        "Encoded BCAST ({} bytes) | Plane-0 Semantic Root: {}",
        artifact.wire_bytes.len(),
        artifact.digests.semantic_root_hash.to_hex()
    );
}
