#!/usr/bin/env bash
# Hamlib dla Linuksa: AppImage i archiwum .tar.gz (add-hamlib-platforms D2).
#
# Buduje Hamlib 4.7.2 ze źródeł (Ubuntu 22.04 ma za starą Hamlib 4.4) i kopiuje do
# target/hamlib-bundle:
#   libhamlib.so.4     prawdziwy plik, RUNPATH $ORIGIN (libusb obok niej),
#   libusb-1.0.so.0    z systemu budującego,
#   LICENSES/          licencje Hamlib (LGPL 2.1) i libusb (D7).
#
# Wymaga: curl, sha256sum, kompilatora C, make, pkg-config, patchelf i nagłówków libusb
# (Ubuntu: apt-get install build-essential pkg-config patchelf libusb-1.0-0-dev).
# Zmienne CPPFLAGS, LDFLAGS i PKG_CONFIG_PATH przechodzą do ./configure bez zmian.
# HAMLIB_BUNDLE_DIR zmienia katalog wyniku.
#
# Zależności gotowej biblioteki poza glibc mogą być tylko w katalogu wyniku (libusb) albo na
# liście SYSTEM_LIBS: inaczej skrypt kończy się błędem, tak jak bundle-hamlib.sh na macOS.
set -euo pipefail

VERSION=4.7.2
SHA256=ae1fcf2dbc80ea0786ea8f047b09399c3f7737d1930442f61a031708ed33e88f
URL="https://github.com/Hamlib/Hamlib/releases/download/$VERSION/hamlib-$VERSION.tar.gz"
# glibc oraz libudev, której wymaga libusb z Ubuntu: jest w każdej dystrybucji z systemd.
SYSTEM_LIBS="linux-vdso.so.1 ld-linux-x86-64.so.2 libc.so.6 libm.so.6 libpthread.so.0 libdl.so.2 librt.so.1 libudev.so.1"

root=$(cd "$(dirname "$0")/.." && pwd)
out=${HAMLIB_BUNDLE_DIR:-$root/target/hamlib-bundle}

fail() {
    echo "bundle-hamlib-linux: $*" >&2
    exit 1
}

for tool in curl sha256sum make pkg-config patchelf ldd strip; do
    command -v "$tool" >/dev/null || fail "brak programu $tool"
done

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

echo "Pobieranie Hamlib $VERSION"
curl -fsSL -o "$work/hamlib.tar.gz" "$URL"
echo "$SHA256  $work/hamlib.tar.gz" | sha256sum -c --quiet - || fail "suma SHA-256 pobranego pliku się nie zgadza"
tar -xzf "$work/hamlib.tar.gz" -C "$work"

echo "Budowanie Hamlib $VERSION"
(
    cd "$work/hamlib-$VERSION"
    ./configure --prefix="$work/install" --disable-static --without-cxx-binding --without-readline \
        --without-xml-support --with-libusb --disable-pytest >"$work/configure.log" 2>&1 ||
        { tail -n 30 "$work/configure.log" >&2; exit 1; }
    make -j"$(nproc)" >"$work/make.log" 2>&1 || { tail -n 30 "$work/make.log" >&2; exit 1; }
    make install >>"$work/make.log" 2>&1 || { tail -n 30 "$work/make.log" >&2; exit 1; }
) || fail "budowanie Hamlib nie powiodło się"

rm -rf "$out"
mkdir -p "$out/LICENSES"
cp -L "$work/install/lib/libhamlib.so.4" "$out/libhamlib.so.4"

libusb=$(ldd "$out/libhamlib.so.4" | awk '$1 == "libusb-1.0.so.0" { print $3 }')
[ -n "$libusb" ] && [ -f "$libusb" ] || fail "Hamlib zbudowana bez libusb (brak nagłówków libusb-1.0?)"
cp -L "$libusb" "$out/libusb-1.0.so.0"
# Bez symboli debugowania (Hamlib z nimi ma ok. 28 MB).
strip --strip-unneeded "$out/libhamlib.so.4" "$out/libusb-1.0.so.0"
patchelf --set-rpath '$ORIGIN' "$out/libhamlib.so.4"
patchelf --set-rpath '$ORIGIN' "$out/libusb-1.0.so.0"
chmod 0644 "$out"/*.so.*

cp "$work/hamlib-$VERSION/COPYING.LIB" "$out/LICENSES/hamlib-COPYING.LIB"
if [ -f /usr/share/doc/libusb-1.0-0/copyright ]; then
    cp /usr/share/doc/libusb-1.0-0/copyright "$out/LICENSES/libusb-copyright"
else
    fail "brak licencji libusb (/usr/share/doc/libusb-1.0-0/copyright)"
fi

# Każda zależność: obok w katalogu wyniku albo z listy SYSTEM_LIBS.
bad=""
for lib in "$out/libhamlib.so.4" "$out/libusb-1.0.so.0"; do
    while read -r name _ path _; do
        name=$(basename "$name")
        case " $SYSTEM_LIBS " in *" $name "*) continue ;; esac
        [ "$(dirname "$path")" = "$out" ] && continue
        bad="$bad $name ($path, z $(basename "$lib"))"
    done < <(ldd "$lib" | grep -v 'statically linked' | sed 's/^[[:space:]]*//')
done
[ -z "$bad" ] || fail "nieoczekiwane zależności:$bad"

version=$(strings "$out/libhamlib.so.4" | grep -m1 '^Hamlib [0-9]' || true)
echo "Gotowe: $out ($version)"
ls -l "$out"
