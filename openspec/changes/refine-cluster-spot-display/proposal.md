# Proposal

## Why

Kolumna Pasmo powtarza informację wynikającą z częstotliwości. Kolorowanie tła przy zwykłych oznaczeniach nowości utrudnia odróżnienie spotów, które mogą dać nowy mnożnik w zawodach.

## What Changes

- Usunąć kolumnę Pasmo z tabeli Clustera. Częstotliwość pozostaje widoczna, a pasmo spotu nadal służy do filtrowania i oceny łączności.
- W trybie Standard pokazywać nowość kolorem tekstu znaku DX, częstotliwości, emisji lub referencji SOTA, zależnie od rodzaju oznaczenia. Wyróżnioną częstotliwość, emisję i referencję SOTA dodatkowo pogrubić.
- W trybie Contest wyróżniać nową stację kolorem znaku DX. Kolor tła całego wiersza ma oznaczać nowy mnożnik.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dx-cluster` obejmuje układ tabeli oraz sposób wyświetlania oznaczeń w trybach Standard i Contest.

## Impact

Zmiana obejmuje widok tabeli spotów w `crates/app/src/cluster_view.rs`. Oznaczenie mnożnika korzysta z oceny spotu w aktywnym profilu zawodów, planowanej w `add-contests`. Zakres obejmuje prezentację spotów w Clusterze.
