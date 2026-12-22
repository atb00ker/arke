#!/usr/bin/env bash
# Builds the image of the optional service and tries it the way deploy/compose.yml runs it.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

compose() { docker compose --project-name arke-test --file deploy/compose.yml "$@"; }
trap 'compose down --volumes' EXIT

compose up --build --detach

for _ in $(seq 30); do
  curl -fs http://127.0.0.1:3000/health >/dev/null && break
  sleep 1
done

post() {
  curl -fsS --max-time 30 -H 'Content-Type: application/json' \
    --data-binary @- "http://127.0.0.1:3000/v1/messages/$1"
}
password="ocean-lamp-seven-gravel-tulip"

protected="$(jq -n --arg password "$password" \
  '{acceptServerProcessing: true, text: "Meet me at noon", $password}' | post protect | jq -er .data.text)"
opened="$(jq -n --arg password "$password" --arg text "$protected" \
  '{acceptServerProcessing: true, $text, $password}' | post open | jq -er .data.text)"
test "$opened" = "Meet me at noon"

if compose logs | grep -E "$password|noon"; then
  echo "The log has content in it" >&2
  exit 1
fi
test -z "$(docker diff "$(compose ps --quiet arke)")"
echo "The image protects, opens, writes nothing and logs no content"
