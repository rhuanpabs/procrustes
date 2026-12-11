#!/usr/bin/env bash
# Grava a versão (commit "chore(release)" + tag) e envia para a main.
# Uso: .github/scripts/push-release.sh vX.Y.Z (com Cargo.toml, Cargo.lock e
# CHANGELOG.md já atualizados e o HEAD no commit que foi testado).
#
# Pode ser repetido sem estrago:
# - a tag já existe (execução repetida depois de uma falha ao criar a
#   release): não faz nada; o passo seguinte só cria a release que faltou;
# - a main andou durante a release: não publica nada agora; a execução
#   disparada pelo push novo publica tudo junto.
set -euo pipefail
version="$1"

git fetch -q --tags origin main
if git rev-parse -q --verify "refs/tags/$version" > /dev/null; then
  echo "A tag $version já existe; falta só a release."
  exit 0
fi
if [ "$(git rev-parse origin/main)" != "$(git rev-parse HEAD)" ]; then
  echo "A main andou durante a release; nada foi publicado agora. A próxima execução publica tudo junto."
  exit 0
fi
git add Cargo.toml Cargo.lock CHANGELOG.md
git commit -q -m "chore(release): $version [skip ci]"
git tag -a "$version" -m "Procrustes $version"
git push -q --atomic origin HEAD:main "$version"
echo "Publicado: $version"
