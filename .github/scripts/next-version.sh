#!/usr/bin/env bash
# Imprime a próxima versão (vX.Y.Z) a partir dos commits desde a última tag.
# - Sem nenhuma tag v*: v1.0.0 (primeira versão).
# - Sem commit que gere versão (só docs/chore/ci/test/...): imprime vazio.
# - Senão: o que o git-cliff calcula (fix/perf → patch, feat → minor,
#   mudança incompatível → major).
set -euo pipefail

last="$(git describe --tags --abbrev=0 --match 'v[0-9]*' 2>/dev/null || true)"
if [ -z "$last" ]; then
  echo "v1.0.0"
  exit 0
fi

pending="$(git cliff --unreleased --context 2>/dev/null | jq '[.[].commits[]] | length')"
if [ "$pending" = "0" ]; then
  echo ""
  exit 0
fi

git cliff --bumped-version 2>/dev/null
