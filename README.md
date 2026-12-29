# ce-replica-blood (`cell:ce.replica@1.0.0` · `ce_replica`)

Pure, deterministic, zero-capability (`caps: []`), C-ABI FFI-ready Blood `v0.0.23` kernel for multi-replica EWMA routing, dead-peer circuit breaking, Always-Start-On-Call cold-start recovery, and availability telemetry on CE-Net.

Live private Observatory UI: **`ce://replicas`** (open natively via `ce-open ce://replicas`).

## Architecture Overview

`ce_replica` has **zero ambient authority** (`caps: []`) and zero floating-point nondeterminism. Every routing decision, quarantine window, admission floor check, and uptime calculation is pure integer math verified under the Blood `v0.0.23` VM:

- **Multi-Replica EWMA Router & Circuit Breaker (`src/router.blood`)**:
  - `ReplicaNode { node_id, app_uri, ewma_ms, err_bps, consecutive_fails, quarantined_until_s, healthy }` (`@derive(Eq, std.Json)`).
  - `update_ewma_ms(prev_ms, sample_ms, alpha_bps) -> u32`: overflow-safe fixed-point EWMA (`0..=10_000` bps, clamped fail-closed) with cold-start seeding when `prev_ms == 0`.
  - `record_failure` & `record_success`: tracks EWMA error rate in basis points, trips circuit-breaker quarantine after `fail_threshold` consecutive failures with capped exponential backoff (`DEFAULT_QUARANTINE_WINDOW_S = 30s`, `MAX_QUARANTINE_WINDOW_S = 300s`), exposes `probe_half_open`, and clears quarantine cleanly upon probe recovery.
  - `select_best_replica(replicas, app_uri, now_s) -> Option<ReplicaNode>` & `rank_replicas`: skips unhealthy, quarantined, wrong-URI, empty-ID, and `100%`-error peers, ranking healthy replicas deterministically by composite EWMA latency + error rate + consecutive-failure penalty with lexicographic tie-breaking.
- **Always-Start-On-Call (`src/autostart.blood`)**:
  - `NodeAdmission { node_id, verdict_code, free_mem_mb, free_disk_gb, load_x100 }`, `AutostartPlan { target_node, app_uri, rollback_target, max_cold_start_ms }`, and `ColdStartReceipt { app_uri, target_node, rollback_target, cold_start_ms, recovered, issued_at_s }` (`@derive(Eq, std.Json)`).
  - Strictly triggers when `0` healthy replicas exist (`HealthyReplicaExists` otherwise).
  - Enforces fail-closed admission floors: `verdict_code != 2` (`0` Admitted / `1` Caution only), `free_mem_mb >= 1024`, `free_disk_gb >= 10`, deterministically selecting the lowest `load_x100` node with an atomic `rollback_target`.
  - Emits verifiable JSON `ColdStartReceipt` and fails closed (`recovered: false`, `apply_cold_start_recovery -> .None`) if the health probe fails or `cold_start_ms > max_cold_start_ms`.
- **Availability Telemetry (`src/telemetry.blood`)**:
  - `@derive(Eq, std.Json)` `DowntimeRecord`, `BenchmarkRecord`, and `AutostartRecord`.
  - `uptime_bps(up_samples, total_samples) -> u32`: fail-closed (`0` on zero samples), floor-conservative (never rounds `99.99%` up to `100.00%`), and overflow-safe near `std.u64.MAX`.
- **C-ABI FFI & Rust Bindings (`src/ffi.blood`, `bindings/`)**:
  - Exports `@export("cer_update_ewma_ms")`, `@export("cer_uptime_bps")`, `@export("cer_node_admitted")`, and `@export("cer_composite_score")` under `ffi: Ffi { symbols: ["cer_*"] }`.
  - Drop-in Rust FFI wrappers live in `bindings/ce_replica.rs` and `bindings/build_rs_snippet.rs`.
- **Observatory UI (`ui/index.html`)**:
  - Zero-CDN, Bloodlang archival-letterpress static Observatory deployed privately on **`ce://replicas`**, complete with an interactive EWMA/circuit-breaker and full Chaos Stop-and-Auto-Recover simulator.

## Quickstart & Verification

```sh
blood test --engine vm
blood check
blood lint
```

## Static Library Build (for Linux / CI Offload Workers)

```sh
blood build ce_replica --release --opt 3 \
  --emit staticlib --emit-header include/ce_replica.h \
  -o dist/libce_replica.a
```

## Deploy the Private `ce://replicas` Observatory

```sh
ce-scale-deploy replicas ./ui --no-sync --json
ce-open ce://replicas
```

## Modules

| File | Responsibility |
| --- | --- |
| `package.blood` | Zero-cap manifest (`name: "ce_replica"`, `version: "0.1.0"`, `caps: []`, `ffi: ["cer_*"]`) |
| `.cell/dna.json` | Canonical `cell:ce.replica@1.0.0` metadata |
| `src/router.blood` | Multi-Replica EWMA router, composite scoring, circuit breaker & half-open probing |
| `src/autostart.blood` | Always-Start-On-Call admission filter, `AutostartPlan`, `ColdStartReceipt`, recovery promotion |
| `src/telemetry.blood` | `DowntimeRecord`, `BenchmarkRecord`, `AutostartRecord` & overflow-safe `uptime_bps` |
| `src/ffi.blood` | C-ABI `@export("cer_*")` surface |
| `src/tests.blood` | Comprehensive Blood VM unit, boundary, 1,000-replica scale & chaos stop-and-auto-recover tests |
| `bindings/ce_replica.rs` | Safe Rust FFI wrappers over `libce_replica.a` |
| `bindings/build_rs_snippet.rs` | Drop-in Cargo `build.rs` integration snippet |
| `ui/index.html` | Bloodlang-styled static Observatory page hosted on `ce://replicas` |

## License

Licensed under the [MIT License](LICENSE). See [CONTRIBUTING.md](CONTRIBUTING.md) and [CHANGELOG.md](CHANGELOG.md).
