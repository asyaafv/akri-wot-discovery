#!/usr/bin/env bash
# Milestone 1: run Akri with its built-in fake devices, take them offline, bring them back.
set -euo pipefail
export KUBECONFIG=$HOME/.kube/config
helm repo add akri-helm-charts https://project-akri.github.io/akri/ >/dev/null 2>&1 || true
helm upgrade --install akri akri-helm-charts/akri --version 0.14.0 \
  --set kubernetesDistro=k3s \
  --set debugEcho.discovery.enabled=true \
  --set debugEcho.configuration.enabled=true \
  --set debugEcho.configuration.brokerPod.image.repository=nginx \
  --set debugEcho.configuration.brokerPod.image.tag=stable-alpine \
  --wait --timeout 4m >/dev/null

count() { kubectl get akrii --no-headers 2>/dev/null | wc -l; }
wait_for() { # COUNT LABEL
  local s=$SECONDS
  until [ "$(count)" = "$1" ]; do
    (( SECONDS - s < 90 )) || { echo "TIMEOUT: $2: want $1 devices, have $(count)"; kubectl get pods,akrii; exit 1; }
    sleep 1
  done
  echo "PASS  $2: $1 devices after $((SECONDS - s)) s"
}
dh() { kubectl exec ds/akri-debug-echo-discovery-daemonset -- /bin/sh -c "echo '$1' > /tmp/debug-echo-availability.txt"; }

wait_for 2 "fake devices found"
kubectl wait --for=condition=Ready pod -l akri.sh/configuration=akri-debug-echo --timeout=90s
kubectl get akric,akrii,pods -o wide
echo "--- what a pod is told about its device"
kubectl exec "$(kubectl get pod -l akri.sh/configuration=akri-debug-echo -o name | head -1)" -- env | grep -i DEBUG_ECHO
dh OFFLINE; wait_for 0 "devices went offline"
dh "";      wait_for 2 "devices came back"
