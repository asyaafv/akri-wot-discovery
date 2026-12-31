# Akri Web of Things discovery handler: plan

Started Dec 2026.
Built by Asya.

## The problem

Akri finds devices near a Kubernetes cluster and turns each one into a Kubernetes resource that apps can ask for. It ships handlers for ONVIF cameras, OPC UA servers, udev (USB) devices, and a debug one. It has none for W3C Web of Things (WoT), the standard where a device publishes a JSON "Thing Description" of what it is and what it can do.

This project adds that handler: give it device or directory URLs, and every matching Thing becomes an Akri Instance.

    simulated Things ─┐
                      ├─ HTTP ─> WoT handler (Rust) ─ gRPC ─> Akri Agent ─> Kubernetes Instances ─> pods
    Thing directory ──┘

## In scope

- Direct Thing URLs, including `/.well-known/wot`
- Thing Description Directories: `GET /things`, following `Link: rel="next"` pages
- Checking the four fields a TD must have: `@context`, `title`, `security`, `securityDefinitions`
- Filtering by title or `@type`
- Passing `WOT_TD_URL`, `WOT_THING_ID` and `WOT_TITLE` to pods as environment variables
- Correct add, remove and outage behavior (the core piece)

## Out of scope

- mDNS discovery: multicast doesn't normally cross pod networks. Good follow-up.
- CoAP, DID, controlling devices, Azure Device Registry (needs an Azure account)
- Real hardware. All devices are **simulated**, and every result must say so.

## The core piece

`src/tracker.rs`, a pure state machine with no network code:

    fn update(&mut self, poll: PollResult) -> Option<Vec<Thing>>   // Some = tell Akri, None = no change

It has to get these right:

1. A directory that answers without a device means the device is gone. A directory that **doesn't answer** says nothing about its devices, so they must not be removed.
2. A device that misses one check may just be slow. Remove it only after N misses in a row.
3. The same Thing found by URL and through a directory is one device.
4. Nothing changed means nothing sent.

Design decisions: what N should be, what identifies a Thing when its optional `id` is missing (the code uses its URL for now, as a placeholder), and how long to trust old data during a long outage.

Failing tests come first, one behavior at a time, then the code that makes them pass.

## Milestones

| # | Ends with |
|---|---|
| 1 | Akri running in local Kubernetes, with its built-in debug handler showing fake devices. Asya can point at each part and say what it does |
| 2 | Our handler registers and shows one simulated Thing from a fixed URL |
| 3 | Tracker done: devices come and go correctly from URLs and a paged directory, with filtering by title or `@type` |
| 4 | Automated end-to-end test in CI, outage test, measurements in RESULTS.md, and a check against Zion (an independent directory) |
| 5 (optional) | Listen to the directory's `/events` stream for faster detection, with polling as backup. Reuses what Asya built for Lapse |

If time runs out, drop 5, then the Zion check.

## Versions and known problems (checked 2026-12-30)

- Akri v0.14.0, Rust 1.88 or newer (edition 2024). Kubernetes 1.33 or newer.
- k3s v1.34.8+k3s1: one of the versions Akri's own CI tests.
- Akri's handler template is stale (Rust 1.54, tonic 0.5). Use `discovery-handlers/debug-echo` at v0.14.0 as the model, and pin `akri-discovery-utils` to that tag.
- Akri patches `h2` in its workspace. Cargo ignores a dependency's patches. We don't need it: the handler works with the Agent without it (tested 2026-12-30).
- akri#867: the Agent can drop a handler for good if its first connection fails. Fix proposed in akri#869. If our handler vanishes after a restart, look here first.
- akri#853: after an Agent restart, Instances can disappear for up to 10 minutes. Don't restart the Agent during measurements.
- After a handler restart, the Agent deletes that handler's Instances (`discovery_configuration_controller.rs`, the `None` branch of `reconcile`), sometimes after the handler has reported again. We repeat the list for 15 s to get past it. Similar to akri#853. Keep this when the tracker replaces the polling loop in milestone 3.
- WSL shuts down when idle, which restarts the whole cluster. Keep a WSL window open during measurements.
- Akri doesn't document WSL2, but it works here: tested 2026-12-30 with `scripts/demo-debug-echo.sh`.
- On first install the Akri controller can crash once with `storage is (re)initializing: TooManyRequests` (`controller/src/main.rs:42` unwraps a temporary error). Kubernetes restarts it and it recovers. Seen 2026-12-30. Possible small upstream fix.
- Devices are checked one at a time, up to 5 s each, so a few slow ones could delay a whole round. Check them in parallel before measuring in milestone 4.

## Setup

In Ubuntu 24.04 on WSL2, as root: `bash scripts/setup-wsl.sh LINUX_USER`. Installs Docker Engine, k3s (with kubectl), Helm, Rust and the protobuf compiler.

## Status

- [x] Milestone 1, setup: Akri runs with fake devices
- [ ] Milestone 1, explore: Asya can explain each part
- [x] Milestone 2, scaffolding: Rust project, handler plumbing, simulated pump, tests, Kubernetes demo
- [x] Milestone 2: `parse_td` in `src/td.rs` (5 tests). Demo passed 2026-12-30
- [ ] Milestones 3 to 5
