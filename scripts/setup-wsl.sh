#!/usr/bin/env bash
# Installs the project's tools in Ubuntu on WSL2. Run as root:  bash setup-wsl.sh LINUX_USER
# Safe to run again: anything already installed is skipped.
set -euo pipefail
U=${1:?usage: setup-wsl.sh LINUX_USER}
H=$(getent passwd "$U" | cut -d: -f6)
K3S=v1.34.8+k3s1      # a version Akri v0.14.0's own CI tests
LOG=$(mktemp -d); export DEBIAN_FRONTEND=noninteractive

apt_tools() {
  apt-get update -q
  apt-get install -yq docker.io docker-buildx build-essential pkg-config libssl-dev protobuf-compiler jq
  systemctl enable --now docker
  usermod -aG docker "$U"
}
k3s_tools() {
  command -v k3s >/dev/null || curl -sfL https://get.k3s.io | INSTALL_K3S_VERSION=$K3S sh -s - --disable traefik
  for _ in $(seq 60); do k3s kubectl get nodes 2>/dev/null | grep -q ' Ready' && break; sleep 2; done
  k3s kubectl get nodes | grep ' Ready'
  install -d -o "$U" -g "$U" "$H/.kube"
  install -m 600 -o "$U" -g "$U" /etc/rancher/k3s/k3s.yaml "$H/.kube/config"
  # k3s's kubectl reads a root-only file unless told otherwise
  grep -q KUBECONFIG "$H/.profile" || echo 'export KUBECONFIG=$HOME/.kube/config' >> "$H/.profile"
}
helm_tools() {
  command -v helm >/dev/null && return
  local v d; v=$(curl -fsSL https://get.helm.sh/helm3-latest-version); d=$(mktemp -d); cd "$d"
  curl -fsSLO "https://get.helm.sh/helm-$v-linux-amd64.tar.gz"
  curl -fsSL "https://get.helm.sh/helm-$v-linux-amd64.tar.gz.sha256sum" | sha256sum -c -
  tar xzf helm-*.tar.gz && install linux-amd64/helm /usr/local/bin/helm
}
rust_tools() {
  runuser -l "$U" -c 'command -v ~/.cargo/bin/cargo >/dev/null || curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y'
}

pids=()
for t in apt k3s helm rust; do ( set -e; "${t}_tools" ) >"$LOG/$t" 2>&1 & pids+=("$!:$t"); done
fail=0
for p in "${pids[@]}"; do
  if wait "${p%%:*}"; then echo "ok    ${p##*:}"; else echo "FAIL  ${p##*:}"; tail -25 "$LOG/${p##*:}"; fail=1; fi
done
exit $fail
