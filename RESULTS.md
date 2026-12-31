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

One run with a temporary `parse_td`, since deleted, to prove the rest works. Replaced by the results below.

| Check (1 simulated pump, checked every 5 s) | Result |
|---|---|
| Pump found and added to Kubernetes | pass, 1 s after the restarts finished |
| App receives `WOT_TD_URL`, `WOT_THING_ID` and `WOT_TITLE`, and the description can be read from that URL inside its container (`wget` in a stand-in nginx app) | pass |
| Pump switched off, then removed | pass, 6 s |
| Pump switched on, then found again | pass, 4 s |

## Milestone 2: with the real `parse_td` (2026-12-30)

`sudo bash scripts/demo-wot.sh`, one run on a clean Akri install. 1 simulated pump, checked every 5 s.

| Check | Result |
|---|---|
| Pump found and added to Kubernetes | pass, 23 s after installing Akri |
| App receives its `WOT_` settings, and the description can be read from `WOT_TD_URL` inside its container (`wget` in a stand-in nginx app) | pass |
| Pump switched off, then removed | pass, 6 s |
| Pump switched on, then found again | pass, 5 s |
| Handler restarted, pump still there | pass |

`bash scripts/check.sh`: format, lint and all 9 tests pass.

### Bug found: restarting the handler could lose the pump

The first run failed. When a handler restarts, Akri's Agent deletes its devices, and that delete could land after the handler had already reported the pump. The Agent then waits up to 10 minutes to look again. The handler now repeats its list for 15 s after the Agent connects.

| Version | Pump missing 12 s after a restart |
|---|---|
| Before | 2 of 4 restarts |
| After | 0 of 8 restarts |

The app using the pump can still be restarted when this happens. That part is Akri's behavior.
