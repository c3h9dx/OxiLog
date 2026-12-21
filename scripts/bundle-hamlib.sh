#!/bin/sh
# Hamlib do paczki OxiLog.app (add-hamlib-direct D6).
#
# Kopiuje libhamlib.4.dylib i jej zależności spoza systemu (np. libusb-1.0) do
# target/hamlib-bundle, zmienia ścieżki na @loader_path (biblioteki leżą obok siebie
# w OxiLog.app/Contents/Frameworks) i podpisuje je. cargo-packager kopiuje je do paczki
# według listy `frameworks` w crates/app/Cargo.toml.
#
# Źródło: HAMLIB_LIB (pełna ścieżka do libhamlib.4.dylib) albo pierwsza znaleziona
# w Homebrew (/opt/homebrew/lib), MacPorts (/opt/local/lib) i /usr/local/lib.
# Podpis: CODESIGN_IDENTITY (domyślnie podpis ad hoc „-”); cargo-packager i tak podpisuje je
# ponownie tożsamością signing-identity z crates/app/Cargo.toml.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
out="$root/target/hamlib-bundle"
identity=${CODESIGN_IDENTITY:--}
# Biblioteki, które musi zawierać lista `frameworks` w crates/app/Cargo.toml.
expected="libhamlib.4.dylib libusb-1.0.0.dylib"

src=${HAMLIB_LIB:-}
if [ -z "$src" ]; then
    for dir in /opt/homebrew/lib /opt/local/lib /usr/local/lib; do
        if [ -f "$dir/libhamlib.4.dylib" ]; then
            src="$dir/libhamlib.4.dylib"
            break
        fi
    done
fi
if [ -z "$src" ] || [ ! -f "$src" ]; then
    echo "bundle-hamlib: nie znaleziono libhamlib.4.dylib (brew install hamlib, port install hamlib albo HAMLIB_LIB=...)" >&2
    exit 1
fi

rm -rf "$out"
mkdir -p "$out"

# Zależności spoza systemu (bez /usr/lib i /System), z pominięciem własnego identyfikatora.
deps() {
    otool -L "$1" | tail -n +2 | awk '{print $1}' | grep -v -e '^/usr/lib/' -e '^/System/' | grep -v -x "$(otool -D "$1" | tail -n 1)" || true
}

# Kopiowanie biblioteki i (rekurencyjnie) jej zależności.
copy() {
    name=$(basename "$1")
    [ -f "$out/$name" ] && return 0
    real=$1
    case "$real" in
        @*) echo "bundle-hamlib: nieobsługiwana ścieżka $real" >&2; exit 1 ;;
    esac
    cp -L "$real" "$out/$name"
    chmod u+w "$out/$name"
    for dep in $(deps "$real"); do
        copy "$dep"
    done
}
copy "$src"

for lib in "$out"/*.dylib; do
    name=$(basename "$lib")
    install_name_tool -id "@loader_path/$name" "$lib"
    for dep in $(deps "$lib"); do
        install_name_tool -change "$dep" "@loader_path/$(basename "$dep")" "$lib"
    done
    codesign --force --timestamp=none --sign "$identity" "$lib"
done

got=$(cd "$out" && ls *.dylib | sort | tr '\n' ' ' | sed 's/ $//')
want=$(echo "$expected" | tr ' ' '\n' | sort | tr '\n' ' ' | sed 's/ $//')
if [ "$got" != "$want" ]; then
    echo "bundle-hamlib: biblioteki ($got) różnią się od listy frameworks w crates/app/Cargo.toml ($want)" >&2
    exit 1
fi

version=$(strings "$out/libhamlib.4.dylib" | grep -m 1 '^Hamlib [0-9]' || true)
echo "bundle-hamlib: $version z $src -> $out"
for lib in "$out"/*.dylib; do
    otool -L "$lib" | tail -n +2
done
