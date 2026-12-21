#!/bin/sh
# Syntetyczne certyfikaty testowe o budowie certyfikatów LoTW (add-lotw-sync D7):
# znak w podmiocie pod OID 1.3.6.1.4.1.12348.1.1 (UTF8String), okres QSO pod .1.2 i .1.3
# oraz DXCC pod .1.4 jako surowe bajty ASCII w OCTET STRING. Klucze są jednorazowe i nie
# trafiają do repozytorium; certyfikaty nie są podpisane przez ARRL.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out="$here/tqsldir/certs/user"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
hex() { printf %s "$1" | od -An -tx1 | tr -s ' \n' ':' | sed 's/^://;s/:$//'; }
cert() { # znak dxcc qso_od qso_do wazny_od wazny_do (YYYYMMDD)
    call=$1 dxcc=$2 from=$3 to=$4 nb=$5 na=$6
    cat > "$tmp/ext.cnf" <<CNF
[ext]
1.3.6.1.4.1.12348.1.2 = DER:$(hex "$from")
1.3.6.1.4.1.12348.1.3 = DER:$(hex "$to")
1.3.6.1.4.1.12348.1.4 = DER:$(hex "$dxcc")
CNF
    # Nazwa dla OID znaku, bo `-subj` pomija atrybuty o nieznanym OID.
    cat > "$tmp/req.cnf" <<CNF
oid_section = oids
[oids]
callSign = 1.3.6.1.4.1.12348.1.1
[req]
distinguished_name = dn
prompt = no
string_mask = utf8only
[dn]
callSign = $call
CN = OxiLog test $call
CNF
    openssl req -new -newkey rsa:2048 -nodes -keyout "$tmp/k.pem" -out "$tmp/r.pem" -config "$tmp/req.cnf"
    openssl x509 -req -in "$tmp/r.pem" -signkey "$tmp/k.pem" -out "$tmp/c.pem" \
        -not_before "${nb}000000Z" -not_after "${na}000000Z" \
        -extfile "$tmp/ext.cnf" -extensions ext
    cat "$tmp/c.pem" >> "$out"
}
: > "$out"
# SP9ABC: stary certyfikat (wygasły) i aktualny; aktualny ma być wybrany.
cert SP9ABC 269 2015-01-01 2019-12-31 20150101 20201231
cert SP9ABC 269 2020-01-01 2035-12-31 20230101 20351231
# SP9ABC/P: aktualny, bez pliku klucza w keys (sam certyfikat).
cert SP9ABC/P 269 2020-01-01 2035-12-31 20230101 20351231
echo "zapisano $out"
