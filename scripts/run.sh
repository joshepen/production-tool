#!/bin/bash
set -e
cd "$(dirname "$0")/.."
trap 'trap - EXIT; kill 0' EXIT # Stop both when this script ends

docker compose up -d --wait
(cd backend && cargo run) &
(cd frontend && npm run dev -- --host) &
wait
