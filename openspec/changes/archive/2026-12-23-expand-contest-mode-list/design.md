# Design

## Context

- `contest_modes` zwraca `definition.modes`, a bez nich emisje z karty Emisje.
- `Definition::allows_mode` przyjmuje przy zapisie emisję z definicji i jej podtryby według `band::mode_matches` (emisja ogólna ADIF).
- `band::MODES` to katalog emisji programu, a `rig::mode_command` ustala polecenie dla radia. Dla SSB nie wysyła go, gdy radio jest już w dowolnej wstędze.

## Goals / Non-Goals

**Goals:** operator może wybrać z listy każdą emisję z katalogu, którą zawody przyjmują.

**Non-Goals:** zmiana definicji zawodów i kontroli przy zapisie; nowe emisje w katalogu; wpisywanie emisji z klawiatury.

## Decisions

### D1. Rozwinięcie według `mode_matches`

Po każdej emisji z definicji lista dostaje pozycje z `band::MODES`, dla których `mode_matches(definicja, emisja)` jest prawdą, bez powtórzeń. To ta sama zasada co przy zapisie, więc lista nie zaproponuje niczego, co program potem odrzuci.

Alternatywa: grupy CW, fonia i cyfrowe z `mode_group`. Odrzucona: SSB dałoby także AM i FM, których zawody SSB nie dopuszczają, a RTTY dałoby FT8.

### D2. SSB zostaje na liście

SSB samo dobiera wstęgę do częstotliwości i jest wygodne przy zmianie pasma. USB i LSB są dla świadomego wyboru.

### D3. Karta Emisje nie ogranicza listy zawodów

Domyślnie USB, LSB, PSK63 i PSK125 są odznaczone na karcie Emisje. Lista zawodów wynika z definicji, więc pokazuje je mimo to, tak jak dotąd pokazywała PSK.

## Risks / Trade-offs

- [Definicja z emisją MFSK dałaby dłuższą listę: FT4, JS8, FST4, Q65] → Wszystkie są tam dozwolone; żadna definicja z pakietu nie podaje MFSK.
- [Zmiana dotyka `choose_contest_mode`, które zmienia też `simplify-bandmap-mode-filter`] → Ta zmiana nie rusza filtra. Do wdrożenia `simplify-bandmap-mode-filter` wybór USB ustawi w filtrze USB, które pasuje także do spotów w SSB; bez USB na liście filtra pokaże on wszystkie emisje. Obie zmiany warto wdrożyć razem.
