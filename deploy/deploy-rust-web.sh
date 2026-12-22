#!/usr/bin/env bash
# Independent static Rust frontend release; API and React stay on their own deploy.
set -euo pipefail
cd "$(dirname "$0")/.."
HOST="${GURU_HOST:-root@13.140.172.130}"
publisher=deploy/rust-web-release.py
case "${1:-deploy}" in
  deploy)
    [[ $# -le 1 ]] || exit 2
    export GURU_WEB_API_ORIGIN="${GURU_WEB_API_ORIGIN:-https://guru-api.shamiladze.com}"
    (cd apps/web-rs && node scripts/trunk.mjs build)
    local_stage=$(mktemp -d)
    remote_stage=
    cleanup() {
      rm -rf -- "$local_stage"
      if [[ "$remote_stage" =~ ^/var/www/guru-rust-releases/\.incoming\.[A-Za-z0-9]+$ ]]; then
        ssh "$HOST" "rm -rf -- '$remote_stage'" || true
      fi
    }
    trap cleanup EXIT
    python3 "$publisher" prepare apps/web-rs/dist "$local_stage"
    remote_stage=$(ssh "$HOST" 'install -d -m755 /var/www/guru-rust-releases && mktemp -d /var/www/guru-rust-releases/.incoming.XXXXXXXX')
    [[ "$remote_stage" =~ ^/var/www/guru-rust-releases/\.incoming\.[A-Za-z0-9]+$ ]]
    rsync -az --checksum "$local_stage/" "$HOST:$remote_stage/"
    ssh "$HOST" "python3 - publish '$remote_stage'" < "$publisher"
    ;;
  rollback)
    [[ $# -le 2 ]] || exit 2
    build="${2:-}"
    [[ -z "$build" || "$build" =~ ^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$ ]] || exit 2
    if [[ -z "$build" ]]; then
      ssh "$HOST" 'python3 - rollback' < "$publisher"
    else
      ssh "$HOST" "python3 - rollback '$build'" < "$publisher"
    fi
    ;;
  status)
    [[ $# -eq 1 ]] || exit 2
    ssh "$HOST" 'python3 - status' < "$publisher"
    ;;
  *)
    echo 'Usage: deploy-rust-web.sh [deploy|status|rollback [BUILD|react]]' >&2
    exit 2
    ;;
esac
