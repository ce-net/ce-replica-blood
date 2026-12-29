# Changelog

All notable changes to `ce-replica-blood` (`cell:ce.replica@1.0.0`, package `ce_replica`) are documented in this file.

## [0.1.0] - 2026-12-29

### Added
- **`src/router.blood` (`ce_replica.router`)**: Pure Blood `v0.0.23` Multi-Replica EWMA Router + Circuit Breaker (`ReplicaNode`, `update_ewma_ms`, `record_success`, `record_failure`, `is_quarantined`, `probe_half_open`, `is_routable`, `score_metrics`, `composite_score`, `healthy_replica_count`, `select_best_replica`, `rank_replicas`). Quarantines unreachable/sleeping peers with capped exponential backoff and deterministically ranks non-quarantined healthy replicas by composite EWMA latency + error rate.
- **`src/autostart.blood` (`ce_replica.autostart`)**: Always-Start-On-Call engine (`NodeAdmission`, `AutostartPlan`, `ColdStartReceipt` with `@derive(Eq, std.Json)`, `is_admitted_metrics`, `is_node_admitted`, `pick_best_admitted_node`, `plan_autostart`, `emit_cold_start_receipt`, `apply_cold_start_recovery`, plus JSON codecs). Triggers strictly when `0` healthy replicas exist, skips `Full` (`verdict_code == 2`), low-RAM (`< 1024 MiB`), and low-disk (`< 10 GiB`) nodes, picks lowest `load_x100`, attaches an atomic rollback target, and fails closed on cold-start SLA overrun or probe failure.
- **`src/telemetry.blood` (`ce_replica.telemetry`)**: Structured `@derive(Eq, std.Json)` `DowntimeRecord`, `BenchmarkRecord`, and `AutostartRecord` envelopes, floor-conservative overflow-safe `uptime_bps(up_samples, total_samples) -> u32`, and JSON codecs.
- **`src/ffi.blood` & `bindings/`**: C-ABI `@export` surface (`cer_update_ewma_ms`, `cer_uptime_bps`, `cer_node_admitted`, `cer_composite_score`) with drop-in Rust bindings (`bindings/ce_replica.rs`, `bindings/build_rs_snippet.rs`).
- **`src/tests.blood`**: Comprehensive Blood VM test suite including 1,000-replica routing scale verification, adversarial boundary tests, and a full end-to-end **chaos stop-and-auto-recover drill**.
- **`ui/index.html`**: Bloodlang-styled static Observatory page hosted privately on `ce://replicas` with an interactive EWMA/circuit-breaker and chaos auto-recovery simulator.
