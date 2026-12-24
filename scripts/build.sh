#!/bin/bash
set -e
cd "$(dirname "$0")/.."

docker compose up -d --wait # sqlx checks the queries against the database
(cd backend && cargo build)
(cd frontend && npm i)
