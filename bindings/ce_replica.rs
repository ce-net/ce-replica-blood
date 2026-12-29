//! Drop-in safe Rust FFI bindings for `libce_replica.a` (built by `blood 0.0.23`).
//!
//! ABI matches `ce_replica` `@export("cer_*")` symbols built with:
//! `blood build ce_replica --release --opt 3 --emit staticlib --emit-header include/ce_replica.h`

/// Basis-points denominator (`100.00% = 10_000 bps`).
pub const BPS_SCALE: u32 = 10_000;

/// Default EWMA smoothing factor (`30.00%` weight on the newest sample).
pub const DEFAULT_EWMA_ALPHA_BPS: u32 = 3_000;

/// Admission verdict code: node is clear and ready for cold starts.
pub const VERDICT_ADMITTED: u8 = 0;

/// Admission verdict code: node is under moderate load but still eligible above floors.
pub const VERDICT_CAUTION: u8 = 1;

/// Admission verdict code: node is full / over capacity and rejected fail-closed.
pub const VERDICT_FULL: u8 = 2;

/// Minimum free memory floor in MiB for Always-Start-On-Call admission.
pub const MIN_FREE_MEM_MB: u64 = 1024;

/// Minimum free disk floor in GiB for Always-Start-On-Call admission.
pub const MIN_FREE_DISK_GB: u64 = 10;

#[link(name = "ce_replica", kind = "static")]
unsafe extern "C" {
    pub fn cer_update_ewma_ms(prev_ms: u32, sample_ms: u32, alpha_bps: u32) -> u32;
    pub fn cer_uptime_bps(up_samples: u64, total_samples: u64) -> u32;
    pub fn cer_node_admitted(verdict_code: u8, free_mem_mb: u64, free_disk_gb: u64) -> u8;
    pub fn cer_composite_score(ewma_ms: u32, err_bps: u32, consecutive_fails: u32) -> u64;

    pub fn blood_last_trap_code() -> i32;
}

/// Update EWMA latency (in ms) using fixed-point `alpha_bps` (`0..=10_000`, clamped fail-closed).
#[inline]
pub fn update_ewma_ms(prev_ms: u32, sample_ms: u32, alpha_bps: u32) -> u32 {
    unsafe { cer_update_ewma_ms(prev_ms, sample_ms, alpha_bps) }
}

/// Compute floor-conservative availability in basis points (`0..=10_000`; `0` when `total_samples == 0`).
#[inline]
pub fn uptime_bps(up_samples: u64, total_samples: u64) -> u32 {
    unsafe { cer_uptime_bps(up_samples, total_samples) }
}

/// Returns `true` iff node admission metrics pass all floors (`verdict_code != 2` and `<= 1`,
/// `free_mem_mb >= 1024`, `free_disk_gb >= 10`).
#[inline]
pub fn is_node_admitted(verdict_code: u8, free_mem_mb: u64, free_disk_gb: u64) -> bool {
    unsafe { cer_node_admitted(verdict_code, free_mem_mb, free_disk_gb) != 0 }
}

/// Compute deterministic composite replica routing score (lower is strictly preferred).
#[inline]
pub fn composite_score(ewma_ms: u32, err_bps: u32, consecutive_fails: u32) -> u64 {
    unsafe { cer_composite_score(ewma_ms, err_bps, consecutive_fails) }
}

/// Return the last Blood runtime trap code on the current thread (`0` = no trap).
#[inline]
pub fn last_trap_code() -> i32 {
    unsafe { blood_last_trap_code() }
}
