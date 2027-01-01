#!/bin/sh
# Puts Swagger UI beside the API page (docs/api/swagger/), from the npm registry. The Pages workflow
# runs it; run it too before opening docs/api/ on your machine. To update: the version, and the hash
# that `npm view swagger-ui-dist@<version> dist.integrity` gives.
set -eu

version=5.36.0
integrity='Lt6/Kb0gXmLdiabLhvso4VdJP9V7qJWB0zh0gzeXUV3+CMOTzMmvpJRSXN7EAjfwixwmoi9ezDbLHiexC7lA9A=='

out="$(dirname "$0")/../docs/api/swagger"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

curl --proto '=https' -fsSL "https://registry.npmjs.org/swagger-ui-dist/-/swagger-ui-dist-$version.tgz" -o "$tmp/swagger.tgz"
[ "$(openssl dgst -sha512 -binary "$tmp/swagger.tgz" | base64 | tr -d '\n')" = "$integrity" ] || {
  echo "Swagger UI $version is not the file it should be." >&2
  exit 1
}
tar -xzf "$tmp/swagger.tgz" -C "$tmp"
mkdir -p "$out"
for file in swagger-ui.css swagger-ui-bundle.js swagger-ui-bundle.js.LICENSE.txt LICENSE NOTICE; do
  cp "$tmp/package/$file" "$out/$file"
done
