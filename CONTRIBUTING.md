# Contributing to `ce-replica-blood`

Thank you for helping strengthen `cell:ce.replica@1.0.0` (`ce_replica`), the zero-capability Pure Blood `v0.0.23` multi-replica router, circuit breaker, and Always-Start-On-Call kernel for CE-Net.

## 1. Install Blood `0.0.23`

Verify your Blood toolchain version:

```sh
blood --version
# Expected: blood 0.0.23 (...)
```

## 2. Run Verification Locally

Every change must pass all three verification gates with zero failures and zero lint findings:

```sh
blood test --engine vm
blood check
blood lint
```

## 3. Architectural & Security Standards

- **Keep `caps: []`**: Core routing, circuit breaking, admission selection, and telemetry math must remain pure, deterministic, and completely free of ambient host I/O.
- **Fail-closed defaults**: Reject empty IDs/URIs, quarantined peers, `100%` error replicas, `Full` (`verdict_code == 2`) or unknown verdicts, low-RAM (`< 1024 MiB`) and low-disk (`< 10 GiB`) nodes, failed probes, and cold-start SLA overruns.
- **Overflow-safe integer math**: Keep EWMA, composite scoring, quarantine backoff, and `uptime_bps` free of floating-point nondeterminism and integer overflow.
- **No committed shell/Python scripts**: Keep this repository pure Blood, typed Rust FFI bindings, documentation, and static HTML UI so `src-commit` passes cleanly.
- **Test every edge case**: Add unit, boundary, and chaos recovery tests in `src/tests.blood`.

## 4. Pull Requests

1. Branch from `main`: `git checkout -b feat/your-change`.
2. Ensure `blood test --engine vm`, `blood check`, and `blood lint` all pass with `0` findings.
3. Keep commits clean and descriptive.
