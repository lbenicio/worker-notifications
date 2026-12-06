#!/usr/bin/env bash
set -euo pipefail

project_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$project_root"
wrangler=(npx --yes wrangler@4)

"${wrangler[@]}" d1 migrations apply notifications --remote --config wrangler.toml
"${wrangler[@]}" deploy --config wrangler.toml
