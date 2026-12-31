#!/usr/bin/env bash
# Milestone 2: build our handler, run it in Akri, and check it finds a simulated pump.
# Run as root (loading images into k3s needs it):  sudo bash scripts/demo-wot.sh
set -euo pipefail
cd "$(dirname "$0")/.."
export KUBECONFIG=/etc/rancher/k3s/k3s.yaml
IMAGE=akri-wot-discovery:dev

echo "building..."
docker build -q -t $IMAGE . >/dev/null
docker save $IMAGE | k3s ctr images import - >/dev/null
helm repo add akri-helm-charts https://project-akri.github.io/akri/ >/dev/null 2>&1 || true
helm uninstall akri --wait --timeout 60s >/dev/null 2>&1 || true   # start clean, so the times mean something
kubectl apply -f k8s/pump.yaml >/dev/null
kubectl rollout restart deploy/pump-1 >/dev/null
helm upgrade --install akri akri-helm-charts/akri --version 0.14.0 -f k8s/akri-values.yaml --wait --timeout 3m >/dev/null
kubectl rollout status deploy/pump-1 --timeout=60s >/dev/null

APP="-l akri.sh/configuration=akri-wot"
# Devices in Kubernetes, leaving out any that are being deleted
count() { kubectl get akrii -o json | jq '[.items[] | select(.metadata.deletionTimestamp == null)] | length'; }
fail() { echo "FAIL  $1"; kubectl get pods,akrii; kubectl logs ds/akri-wot-discovery-daemonset --tail=15; exit 1; }
wait_for() { # COUNT LABEL
  local s=$SECONDS
  until [ "$(count)" = "$1" ]; do (( SECONDS - s < 60 )) || fail "$2 (have $(count), want $1)"; sleep 1; done
  echo "PASS  $2 ($((SECONDS - s)) s)"
}

wait_for 1 "pump found and added to Kubernetes"
for _ in $(seq 30); do kubectl get pod $APP -o name | grep -q . && break; sleep 1; done
kubectl wait --for=condition=Ready pod $APP --timeout=60s >/dev/null || fail "app for the pump did not start"
POD=$(kubectl get pod $APP -o name | head -1)
echo "--- what the app is told about its device"
kubectl exec "$POD" -- env | grep -E '^WOT_(TD_URL|THING_ID|TITLE)=' || fail "no WOT_ settings in the app"
kubectl exec "$POD" -- sh -c 'wget -qO- "$WOT_TD_URL"' | grep -q '"title":"Simulated pump-1"' || fail "app could not read the pump"
echo "PASS  the app read the pump's description from WOT_TD_URL"
kubectl scale deploy/pump-1 --replicas=0 >/dev/null; wait_for 0 "pump switched off and removed"
kubectl scale deploy/pump-1 --replicas=1 >/dev/null; wait_for 1 "pump switched on and found again"
# A restarted handler must not lose devices. Wait first: Akri deletes them for a moment.
kubectl rollout restart ds/akri-wot-discovery-daemonset >/dev/null
kubectl rollout status ds/akri-wot-discovery-daemonset --timeout=60s >/dev/null
sleep 12; wait_for 1 "handler restarted and the pump is still there"
