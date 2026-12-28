#!/bin/bash
# Próba aktualizacji 0.1.0 → 0.1.1 na macOS i Linuksie (add-self-update D10):
#   spikes/self-update/run.sh <pusty katalog roboczy> [adres:port urządzenia w sieci lokalnej]
# Wymaga cargo-packager 0.11.8 i python3. Kończy się błędem, gdy nowa wersja się nie uruchomi.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
work=$1
lan=${2:-}
port=8765
state="$HOME/.oxilog-self-update-spike"
mkdir -p "$work/www" "$work/app"
work=$(cd "$work" && pwd)
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$work/target}
export CARGO_PACKAGER_SIGN_PRIVATE_KEY_PASSWORD=test COPYFILE_DISABLE=1

case $(uname) in
    Darwin) format=app target=macos-aarch64 suffix=macos-arm64.app.tar.gz ;;
    *) format=appimage target=linux-x86_64 suffix=linux-x64.AppImage ;;
esac

[ -f "$work/key" ] || cargo packager signer generate --ci --path "$work/key" > /dev/null
SPIKE_KEY=$(cat "$work/key.pub")
export SPIKE_KEY SPIKE_URL="http://127.0.0.1:$port/latest.json"

build() { # <wersja>: gotowa paczka w $work/$1
    SPIKE_VERSION=$1 cargo build --release --manifest-path "$here/Cargo.toml"
    mkdir -p "$work/$1"
    sed -e "s|@VERSION@|$1|" -e "s|@OUT@|$work/$1|" -e "s|@BIN@|$CARGO_TARGET_DIR/release|" \
        -e "s|@ROOT@|$root|" -e "s|@FORMAT@|$format|" "$here/packager.toml" > "$work/packager-$1.toml"
    cargo packager --release --config "$work/packager-$1.toml"
}
build 0.1.1
name=Spike-0.1.1-$suffix
if [ $format = app ]; then
    tar -czf "$work/www/$name" -C "$work/0.1.1" Spike.app
else
    cp "$work"/0.1.1/*.AppImage "$work/www/$name"
fi
cargo packager signer sign -k "$work/key" "$work/www/$name"
build 0.1.0
printf '{"version":"0.1.1","notes":"Próba","format":"%s","platforms":{"%s":{"url":"http://127.0.0.1:%s/%s","signature":"%s","format":"%s"}}}\n' \
    $format $target $port "$name" "$(cat "$work/www/$name.sig")" $format > "$work/www/latest.json"

rm -rf "$state" "$work/app"
mkdir -p "$state" "$work/app"
echo auto > "$state/config.txt"
[ -z "$lan" ] || printf 'lan=%s\nstay\n' "$lan" >> "$state/config.txt"
python3 -m http.server $port --bind 127.0.0.1 --directory "$work/www" 2> "$work/server.log" &
server=$!
trap 'kill $server' EXIT
if [ $format = app ]; then
    cp -R "$work/0.1.0/Spike.app" "$work/app/"
    open -n "$work/app/Spike.app"
else
    cp "$work"/0.1.0/*.AppImage "$work/app/Spike.AppImage"
    chmod +x "$work/app/Spike.AppImage"
    "$work/app/Spike.AppImage" > "$work/app.log" 2>&1 &
fi
done_line='^\[0.1.1 .*\] end$'
limit=60
if [ -n "$lan" ]; then
    # Czas na odpowiedź na pytanie systemu o sieć lokalną.
    done_line='^\[0.1.1 .*\] lan attempt .*reached=true' limit=1800
fi
for _ in $(seq $limit); do
    if grep -q "$done_line" "$state/log.txt" 2> /dev/null; then break; fi
    sleep 1
done
cat "$state/log.txt" "$work/server.log"
grep -q "$done_line" "$state/log.txt"
