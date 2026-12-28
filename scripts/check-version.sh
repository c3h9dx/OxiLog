#!/bin/sh
# Sprawdza, czy wersja z tagu wydania jest wpisana wszędzie tam, gdzie program i paczki ją podają
# (add-self-update D9).
#
# Użycie: scripts/check-version.sh v0.2.0 [katalog repozytorium]
set -eu

tag=${1:?podaj tag, np. v0.2.0}
root=${2:-$(cd "$(dirname "$0")/.." && pwd)}
version=${tag#v}
status=0

if [ "$version" = "$tag" ]; then
    echo "check-version: tag $tag nie zaczyna się od v" >&2
    exit 1
fi
for file in Cargo.toml crates/app/packager-linux.toml crates/app/packager-windows.toml; do
    found=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/$file" | head -n 1)
    if [ "$found" != "$version" ]; then
        echo "check-version: $file ma wersję ${found:-(brak)}, a tag $version" >&2
        status=1
    fi
done
[ "$status" -eq 0 ] && echo "check-version: wersja $version"
exit "$status"
