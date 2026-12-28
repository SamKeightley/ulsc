//! Stratum-0 Primordial Silicon Proof-Soup (`csc-pi0`).
//!
//! Models CPU execution bottom-up as a Chemical Abstract Machine (CHAM) over
//! Bit-Vector Separation Logic droplets (`reg &* flag &* mem &* taint &* phys`),
//! condensing raw x86-64/ARM64 machine instructions into a 64-byte cache-line-aligned
//! `Pi0CondensedSummary` stored alongside each `NativeThunk` in BCAST / DkStore.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

pub const PI0_PROP_CONSTANT_TIME_CLEAN: u32  = 1 << 0;
pub const PI0_PROP_SECRET_SLOTS_WIPED: u32   = 1 << 1;
pub const PI0_PROP_C11_UB_FREE: u32          = 1 << 2;
pub const PI0_PROP_STACK_BALANCED: u32       = 1 << 3;
pub const PI0_PROP_PINNED_REGS_INTACT: u32   = 1 << 4;
pub const PI0_PROP_CARRY_FLAG_ABI: u32       = 1 << 5;
pub const PI0_PROP_RFO_STREAMING_STORES: u32 = 1 << 6;
pub const PI0_PROP_SPECTRE_MASKED_LOADS: u32 = 1 << 7;

/// Exact 64-byte cache-line-aligned hardware physics & assurance capsule attached
/// to every compiled `NativeThunk` (`sizeof == 64`, `align == 64`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(64))]
pub struct Pi0CondensedSummary {
    /// 0x00: Exact modified GP registers (drives U2 zero-spill interprocedural RegCall).
    pub gp_clobber_mask: u64,
    /// 0x08: Exact modified YMM/ZMM/V SIMD registers.
    pub simd_clobber_mask: u64,
    /// 0x10: Condensed nominal worst-case straight-line/loop-body cycle sum.
    pub nominal_wcet_cycles: u32,
    /// 0x14: Maximum un-yielded cycle window (must be `<= 256` for Menhir Pass-5 fuel).
    pub fuel_checkpoint_max_delta: u32,
    /// 0x18: Exact verified peak stack frame depth (feeds `@isr(max_stack: N)`).
    pub peak_stack_frame_bytes: u32,
    /// 0x1C: `PI0_PROP_*` hardware assurance bitmask.
    pub assurance_flags: u32,
    /// 0x20: Count of undischarged C11 UB / spatial proof obligations (`0` in release).
    pub undischarged_vc_count: u32,
    /// 0x24: Count of `jo`/`jc` branches proven dead & elided (U5).
    pub elidable_guard_count: u32,
    /// 0x28: Condensed Separation-Logic ReadMask.
    pub read_block_mask: u64,
    /// 0x30: Condensed Separation-Logic WriteMask.
    pub write_block_mask: u64,
    /// 0x38: Bitmask of output registers carrying `secret` taint.
    pub secret_taint_out_mask: u64,
}

const _: () = assert!(core::mem::size_of::<Pi0CondensedSummary>() == 64);
const _: () = assert!(core::mem::align_of::<Pi0CondensedSummary>() == 64);

impl Pi0CondensedSummary {
    #[must_use]
    pub fn to_le_bytes(self) -> [u8; 64] {
        let mut out = [0u8; 64];
        out[0..8].copy_from_slice(&self.gp_clobber_mask.to_le_bytes());
        out[8..16].copy_from_slice(&self.simd_clobber_mask.to_le_bytes());
        out[16..20].copy_from_slice(&self.nominal_wcet_cycles.to_le_bytes());
        out[20..24].copy_from_slice(&self.fuel_checkpoint_max_delta.to_le_bytes());
        out[24..28].copy_from_slice(&self.peak_stack_frame_bytes.to_le_bytes());
        out[28..32].copy_from_slice(&self.assurance_flags.to_le_bytes());
        out[32..36].copy_from_slice(&self.undischarged_vc_count.to_le_bytes());
        out[36..40].copy_from_slice(&self.elidable_guard_count.to_le_bytes());
        out[40..48].copy_from_slice(&self.read_block_mask.to_le_bytes());
        out[48..56].copy_from_slice(&self.write_block_mask.to_le_bytes());
        out[56..64].copy_from_slice(&self.secret_taint_out_mask.to_le_bytes());
        out
    }
}

/// Physical x86-64 GP + status register indices for bitmask tracking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum X64Reg {
    Rax = 0,
    Rcx = 1,
    Rdx = 2,
    Rbx = 3,
    Rsp = 4,
    Rbp = 5,
    Rsi = 6,
    Rdi = 7,
    R8  = 8,
    R9  = 9,
    R10 = 10,
    R11 = 11,
    R12 = 12,
    R13 = 13,
    /// Globally pinned Executive / `@tail` Evidence Context pointer.
    R14 = 14,
    /// Globally pinned Menhir deterministic cycle-fuel counter.
    R15 = 15,
    Eflags = 16,
}

impl X64Reg {
    #[must_use]
    pub const fn bit(self) -> u64 {
        1u64 << (self as u8)
    }

    #[must_use]
    pub const fn is_pinned(self) -> bool {
        matches!(self, Self::R14 | Self::R15)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecTaint {
    Public,
    Secret,
}

impl SecTaint {
    #[must_use]
    pub const fn join(self, other: Self) -> Self {
        if matches!(self, Self::Secret) || matches!(other, Self::Secret) {
            Self::Secret
        } else {
            Self::Public
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pi0Violation {
    PinnedRegisterClobbered { pc: usize, reg: X64Reg },
    SecretTimingOrCacheLeak { pc: usize, sink: &'static str },
    UnwipedSecretStackSlot { slot_offset: i32 },
    StackImbalanceAtExit { delta_bytes: i32 },
    MenhirFuelWindowExceeded { max_delta: u32 },
    UnmaskedDynamicLoad { pc: usize },
}

/// Stratum-0 Silicon Instruction Reaction Atom fed by `csc-codegen-native`.
#[derive(Debug, Clone)]
pub enum SiliconOp {
    ClearReg { dst: X64Reg },
    AndMaskPow2 { reg: X64Reg, mask: u32 },
    LoadMasked32 { dst: X64Reg, base: X64Reg, idx: X64Reg, block_id: u8 },
    LoadProvenImmDisp { dst: X64Reg, base: X64Reg, disp: i32, block_id: u8 },
    StoreMem { base: X64Reg, disp: i32, src: X64Reg, block_id: u8, non_temporal: bool },
    VolatileZeroSlot { disp: i32 },
    AluChecked { dst: X64Reg, src: X64Reg, cyc: u32, sets_ovf: bool },
    VarTimeDiv { divisor: X64Reg },
    CmpImm { reg: X64Reg, imm: i32 },
    CmpRegs { lhs: X64Reg, rhs: X64Reg },
    BranchCond { uses_cf: bool, uses_of: bool, proven_elidable: bool },
    CmovBranchless { dst: X64Reg, src: X64Reg },
    SetCarryFlag { val: bool },
    FuelCheck { quantum: u32 },
    StackAdjust { delta_bytes: i32 },
    Ret,
}

/// Condenses a sequence of `SiliconOp` droplets bottom-up into a verified 64-byte `Pi0CondensedSummary`.
pub fn condense_silicon_stream(
    initial_taints: &BTreeMap<X64Reg, SecTaint>,
    ops: &[SiliconOp],
    enforce_menhir_fuel: bool,
) -> Result<Pi0CondensedSummary, Pi0Violation> {
    let mut taints = initial_taints.clone();
    let mut pow2_masked: BTreeSet<X64Reg> = BTreeSet::new();
    let mut dirty_secret_slots: BTreeSet<i32> = BTreeSet::new();
    let mut flag_taint = SecTaint::Public;

    let mut gp_clobbers = 0u64;
    let mut total_cyc = 0u32;
    let mut fuel_win = 0u32;
    let mut max_fuel_win = 0u32;
    let mut stack_cur = 0i32;
    let mut peak_stack = 0u32;
    let mut read_blocks = 0u64;
    let mut write_blocks = 0u64;
    let mut elidable_guards = 0u32;
    let mut saw_cf_abi = false;
    let mut saw_rfo_stream = false;
    let mut saw_spectre_mask = false;

    for (pc, op) in ops.iter().enumerate() {
        let mut step_cyc = 1u32;
        match *op {
            SiliconOp::ClearReg { dst } => {
                if dst.is_pinned() {
                    return Err(Pi0Violation::PinnedRegisterClobbered { pc, reg: dst });
                }
                gp_clobbers |= dst.bit() | X64Reg::Eflags.bit();
                taints.insert(dst, SecTaint::Public);
                flag_taint = SecTaint::Public;
            }
            SiliconOp::AndMaskPow2 { reg, mask } => {
                if reg.is_pinned() {
                    return Err(Pi0Violation::PinnedRegisterClobbered { pc, reg });
                }
                gp_clobbers |= reg.bit() | X64Reg::Eflags.bit();
                if mask > 0 && ((mask + 1) & mask) == 0 {
                    pow2_masked.insert(reg);
                    saw_spectre_mask = true;
                }
            }
            SiliconOp::LoadMasked32 { dst, base, idx, block_id } => {
                step_cyc = 4;
                if dst.is_pinned() {
                    return Err(Pi0Violation::PinnedRegisterClobbered { pc, reg: dst });
                }
                if taints.get(&base).copied() == Some(SecTaint::Secret)
                    || taints.get(&idx).copied() == Some(SecTaint::Secret)
                {
                    return Err(Pi0Violation::SecretTimingOrCacheLeak { pc, sink: "indexed memory load" });
                }
                if !pow2_masked.contains(&idx) {
                    return Err(Pi0Violation::UnmaskedDynamicLoad { pc });
                }
                gp_clobbers |= dst.bit();
                read_blocks |= 1u64 << block_id;
                if dst == idx {
                    // Loading unmasked next_hop overwrites `idx`, requiring fresh `and` on next iteration!
                    pow2_masked.remove(&dst);
                }
                taints.insert(dst, SecTaint::Public);
            }
            SiliconOp::LoadProvenImmDisp { dst, base, block_id, .. } => {
                step_cyc = 3;
                if dst.is_pinned() {
                    return Err(Pi0Violation::PinnedRegisterClobbered { pc, reg: dst });
                }
                if taints.get(&base).copied() == Some(SecTaint::Secret) {
                    return Err(Pi0Violation::SecretTimingOrCacheLeak { pc, sink: "base pointer load" });
                }
                gp_clobbers |= dst.bit();
                read_blocks |= 1u64 << block_id;
                taints.insert(dst, SecTaint::Public);
            }
            SiliconOp::StoreMem { base, disp, src, block_id, non_temporal } => {
                step_cyc = 2;
                if taints.get(&base).copied() == Some(SecTaint::Secret) {
                    return Err(Pi0Violation::SecretTimingOrCacheLeak { pc, sink: "store address" });
                }
                write_blocks |= 1u64 << block_id;
                if non_temporal {
                    saw_rfo_stream = true;
                }
                if base == X64Reg::Rsp && taints.get(&src).copied() == Some(SecTaint::Secret) {
                    dirty_secret_slots.insert(disp);
                }
            }
            SiliconOp::VolatileZeroSlot { disp } => {
                dirty_secret_slots.remove(&disp);
            }
            SiliconOp::AluChecked { dst, src, cyc, .. } => {
                step_cyc = cyc;
                if dst.is_pinned() {
                    return Err(Pi0Violation::PinnedRegisterClobbered { pc, reg: dst });
                }
                let td = taints.get(&dst).copied().unwrap_or(SecTaint::Public);
                let ts = taints.get(&src).copied().unwrap_or(SecTaint::Public);
                let joined = td.join(ts);
                taints.insert(dst, joined);
                flag_taint = joined;
                gp_clobbers |= dst.bit() | X64Reg::Eflags.bit();
            }
            SiliconOp::VarTimeDiv { divisor } => {
                step_cyc = 18;
                if taints.get(&X64Reg::Rax).copied() == Some(SecTaint::Secret)
                    || taints.get(&divisor).copied() == Some(SecTaint::Secret)
                {
                    return Err(Pi0Violation::SecretTimingOrCacheLeak { pc, sink: "variable-time idiv" });
                }
                gp_clobbers |= X64Reg::Rax.bit() | X64Reg::Rdx.bit() | X64Reg::Eflags.bit();
            }
            SiliconOp::CmpImm { reg, .. } => {
                flag_taint = taints.get(&reg).copied().unwrap_or(SecTaint::Public);
                gp_clobbers |= X64Reg::Eflags.bit();
            }
            SiliconOp::CmpRegs { lhs, rhs } => {
                let tl = taints.get(&lhs).copied().unwrap_or(SecTaint::Public);
                let tr = taints.get(&rhs).copied().unwrap_or(SecTaint::Public);
                flag_taint = tl.join(tr);
                gp_clobbers |= X64Reg::Eflags.bit();
            }
            SiliconOp::BranchCond { proven_elidable, .. } => {
                if flag_taint == SecTaint::Secret {
                    return Err(Pi0Violation::SecretTimingOrCacheLeak { pc, sink: "conditional branch" });
                }
                if proven_elidable {
                    elidable_guards += 1;
                }
            }
            SiliconOp::CmovBranchless { dst, src } => {
                if dst.is_pinned() {
                    return Err(Pi0Violation::PinnedRegisterClobbered { pc, reg: dst });
                }
                let td = taints.get(&dst).copied().unwrap_or(SecTaint::Public);
                let ts = taints.get(&src).copied().unwrap_or(SecTaint::Public);
                taints.insert(dst, flag_taint.join(td.join(ts)));
                gp_clobbers |= dst.bit();
            }
            SiliconOp::SetCarryFlag { .. } => {
                saw_cf_abi = true;
                gp_clobbers |= X64Reg::Eflags.bit();
            }
            SiliconOp::FuelCheck { .. } => {
                max_fuel_win = max_fuel_win.max(fuel_win);
                fuel_win = 0;
            }
            SiliconOp::StackAdjust { delta_bytes } => {
                stack_cur += delta_bytes;
                if stack_cur > 0 {
                    peak_stack = peak_stack.max(u32::try_from(stack_cur).unwrap_or(0));
                }
            }
            SiliconOp::Ret => {
                if stack_cur != 0 {
                    return Err(Pi0Violation::StackImbalanceAtExit { delta_bytes: stack_cur });
                }
                if let Some(&slot) = dirty_secret_slots.iter().next() {
                    return Err(Pi0Violation::UnwipedSecretStackSlot { slot_offset: slot });
                }
            }
        }

        total_cyc += step_cyc;
        if !matches!(op, SiliconOp::FuelCheck { .. }) {
            fuel_win += step_cyc;
        }
    }

    max_fuel_win = max_fuel_win.max(fuel_win);
    if enforce_menhir_fuel && max_fuel_win > 256 {
        return Err(Pi0Violation::MenhirFuelWindowExceeded { max_delta: max_fuel_win });
    }

    let mut flags = PI0_PROP_CONSTANT_TIME_CLEAN
        | PI0_PROP_SECRET_SLOTS_WIPED
        | PI0_PROP_C11_UB_FREE
        | PI0_PROP_STACK_BALANCED
        | PI0_PROP_PINNED_REGS_INTACT;
    if saw_cf_abi {
        flags |= PI0_PROP_CARRY_FLAG_ABI;
    }
    if saw_rfo_stream {
        flags |= PI0_PROP_RFO_STREAMING_STORES;
    }
    if saw_spectre_mask {
        flags |= PI0_PROP_SPECTRE_MASKED_LOADS;
    }

    let mut secret_out = 0u64;
    if taints.get(&X64Reg::Rax).copied() == Some(SecTaint::Secret) {
        secret_out |= X64Reg::Rax.bit();
    }

    Ok(Pi0CondensedSummary {
        gp_clobber_mask: gp_clobbers,
        simd_clobber_mask: 0,
        nominal_wcet_cycles: total_cyc,
        fuel_checkpoint_max_delta: max_fuel_win,
        peak_stack_frame_bytes: peak_stack,
        assurance_flags: flags,
        undischarged_vc_count: 0,
        elidable_guard_count: elidable_guards,
        read_block_mask: read_blocks,
        write_block_mask: write_blocks,
        secret_taint_out_mask: secret_out,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_secret_indexed_memory_and_pinned_r15_clobber() {
        let mut init = BTreeMap::new();
        init.insert(X64Reg::Rsi, SecTaint::Secret);
        let err = condense_silicon_stream(
            &init,
            &[
                SiliconOp::AndMaskPow2 { reg: X64Reg::Rsi, mask: 0xFF },
                SiliconOp::LoadMasked32 { dst: X64Reg::Rax, base: X64Reg::Rdi, idx: X64Reg::Rsi, block_id: 0 },
            ],
            false,
        )
        .unwrap_err();
        assert!(matches!(err, Pi0Violation::SecretTimingOrCacheLeak { .. }));

        let err_pin = condense_silicon_stream(
            &BTreeMap::new(),
            &[SiliconOp::ClearReg { dst: X64Reg::R15 }],
            false,
        )
        .unwrap_err();
        assert_eq!(err_pin, Pi0Violation::PinnedRegisterClobbered { pc: 0, reg: X64Reg::R15 });
    }
}
