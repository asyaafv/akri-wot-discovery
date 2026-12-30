# Results

All devices are **simulated**.

Machine: Windows 11, Ryzen 7 9800X3D, Ubuntu 24.04 on WSL2 (8 CPUs, 23 GB visible). Akri 0.14.0, k3s v1.34.8+k3s1, Helm 3.22.2, Rust 1.101.0, Docker 29.1.3.

## Milestone 1: Akri's own debug handler (2026-12-30)

`bash scripts/demo-debug-echo.sh`, one run. This is Akri's code, not ours. It is a baseline.

| Check | Result |
|---|---|
| 2 fake devices found after install | pass, 7 s after Helm finished |
| Devices removed when taken offline | pass, 10 s |
| Devices return when back online | pass, 9 s |

The debug handler checks every 10 seconds, which is why changes take up to about 10 s.

## Milestone 2: scaffolding check (2026-12-30)

**Provisional.** `scripts/demo-wot.sh` ran once with a temporary `parse_td`, since deleted, to prove the rest works. Run it again with the final version and record that result here.

| Check (1 simulated pump, checked every 5 s) | Result |
|---|---|
| Pump found and added to Kubernetes | pass, 1 s after the restarts finished |
| App receives `WOT_TD_URL`, `WOT_THING_ID` and `WOT_TITLE`, and the description can be read from that URL inside its container (`wget` in a stand-in nginx app) | pass |
| Pump switched off, then removed | pass, 6 s |
| Pump switched on, then found again | pass, 4 s |
