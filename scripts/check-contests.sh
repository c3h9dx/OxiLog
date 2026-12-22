#!/bin/sh
# Sprawdza, czy paczka zawiera wszystkie definicje zawodów z repozytorium
# (add-bundled-contests D5): nazwy plików *.ron i ich treść muszą być takie same.
#
# Użycie: scripts/check-contests.sh <katalog definicji w paczce>
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
dir=${1:?podaj katalog definicji w paczce}
status=0
count=0

for file in "$root"/contests/*.ron; do
    name=$(basename "$file")
    count=$((count + 1))
    if ! cmp -s "$file" "$dir/$name"; then
        echo "check-contests: w $dir brakuje $name albo plik ma inną treść" >&2
        status=1
    fi
done
for file in "$dir"/*.ron; do
    if [ -e "$file" ] && [ ! -e "$root/contests/$(basename "$file")" ]; then
        echo "check-contests: $file nie pochodzi z repozytorium" >&2
        status=1
    fi
done
[ "$status" -eq 0 ] && echo "check-contests: $count definicji w $dir"
exit "$status"
