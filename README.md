# Akri Web of Things discovery handler

Finds devices that describe themselves with [W3C Web of Things](https://www.w3.org/TR/wot-thing-description11/) and adds them to Kubernetes through [Akri](https://docs.akri.sh), so apps can ask for a device by name.

**Status: in progress, milestone 2 of 5.** It finds one simulated pump at a fixed address, hands it to an app, and notices when it goes away and comes back.

## Run it

Needs Ubuntu 24.04 (WSL2 works). As root, once: `bash scripts/setup-wsl.sh YOUR_LINUX_USER`

| Command | What it does |
|---|---|
| `bash scripts/check.sh td` | Tests for reading device descriptions |
| `bash scripts/check.sh` | Formatting, lint and all tests |
| `sudo bash scripts/demo-wot.sh` | Builds the handler, runs it in Kubernetes and checks it finds a simulated pump |
| `bash scripts/demo-debug-echo.sh` | Akri's own demo with fake devices |

## What it doesn't do yet

- Read device directories, or tolerate a device that misses one check (milestone 3)
- mDNS, CoAP, real hardware. The pump is simulated.

## License

Apache 2.0, the same as Akri. See [LICENSE](LICENSE).
