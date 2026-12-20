# Tasks

## 1. Wpisy w pętli danych online

- [x] 1.1 Dodać do `Dataset` nazwę zbioru i opis nowych wartości (CTY: liczba krajów; Big CTY: wydanie i liczba krajów; pogoda kosmiczna: K i SFI z czasami pomiarów) z kluczami w `pl.ftl` i `en.ftl`. Sprawdzić testem opisy dla danych wzorcowych CTY, Big CTY i pogody kosmicznej.
- [x] 1.2 W `online::run` dodać wpisy INFO przed każdą próbą i po sukcesie oraz WARN po błędzie (przyczyna i godzina następnej próby) i po nieudanym zapisie kopii. Kroki pobrania Big CTY rejestrować jako DEBUG. Sprawdzić testami na wstrzykniętym pobieraniu: sukces, błąd sieci, odrzucone dane, ponowienie oraz brak wpisów o próbie, gdy kopia jest świeża.

## 2. Kopie przy starcie

- [x] 2.1 Przy wczytaniu kopii CTY, Big CTY i pogody kosmicznej na starcie dodać wpis INFO z datą pobrania, INFO przy braku kopii i WARN przy kopii nieczytelnej, bez powtórzenia wpisu w pętli. Sprawdzić testem start z kopią i bez kopii oraz brak wpisów o próbach przy wyłączonym pobieraniu.

## 3. Dokumentacja i weryfikacja

- [x] 3.1 Opisać wpisy w README (Dziennik programu, Dane z internetu) i w `docs/zrodla-danych-dxcc.md`, z przykładami wpisów zgodnymi z testami.
- [x] 3.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate log-online-data-fetches --strict`.

## Workflow follow-up

- Przed archiwizacją tej zmiany zarchiwizować `use-big-cty-in-standard`.
