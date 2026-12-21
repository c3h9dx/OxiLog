# Zadania

## 1. Dane pogody kosmicznej

- [x] 1.1 Dodać plik wzorcowy `crates/app/tests/data/daily-geomagnetic-indices.txt` (próbka z 21 grudnia 2026 z niepełnym wierszem bieżącej doby) i parser Ap z ostatniej pełnej doby. Dodać trzeci adres do zbioru `space-weather` i zmienić odstęp na 15 min. Testy: Ap 6 za 2026-12-20, pominięcie wiersza z `-1`, błąd dla nieznanego formatu, opis INFO `K … , A 6 (2026-12-20), SFI …`.
- [x] 1.2 Zastąpić `is_stale` oknami ważności (`valid_at` dla K, A i SFI) według design.md. Testy granic: K ważne o 15:30 i nieważne o 15:31 dla okresu 09–12, SFI z 22:00 ważne następnego dnia o 18:00 i nieważne po 00:00 kolejnego, Ap za 20.12 ważne do 22.12 03:00, wartości nieważne przed początkiem okresu.
- [x] 1.3 Napis na mapie: tylko ważne wartości w kolejności K, A, SFI z kropką dziesiętną w obu językach, bez oznaczenia „nieaktualne”, brak napisu bez ważnych wartości. Usunąć klucz `map-space-weather-stale` z PL i EN. Testy dla „K 2.3 · A 6 · SFI 145” po polsku i angielsku, samego „A 6 · SFI 145” i braku napisu.
- [x] 1.4 Jeden wpis INFO `Space weather <POLE> expired (…)` przy utracie ważności (sprawdzenie przy `MapTick` i po pobraniu), zerowany po nowych danych. Test: jeden wpis przy kilku kolejnych sprawdzeniach i ponowny po nowych danych i kolejnej utracie.

## 2. QSO i ADIF

- [x] 2.1 Kolumny `sfi`, `k_index` i `a_index` w `0001_init.sql` i w widoku `0008_adif_extra.sql`, pola w modelu QSO (`NewQso`, `Qso`, zapis i odczyt w store), zachowanie w Edycji QSO. Odwzorowanie ADIF z zakresami 0–300, 0–9, 0–400 w imporcie i eksporcie. Testy: import i eksport rekordu z trzema polami bez pól dodatkowych, `K_INDEX` 12 jako pole dodatkowe wracające w eksporcie, import bez pól nie dopisuje wartości, Edycja QSO zachowuje wartości.
- [x] 2.2 Dopisywanie ważnych w chwili QSO wartości w `submit_qso` i przy zapisie `LoggedADIF` (tylko pola nieobecne w rekordzie), z zaokrągleniem Kp i SFI i wpisem DEBUG z dopisanymi i pominiętymi polami ADIF. Testy aplikacji: QSO z SFI 145, K 3, A 6 przy Kp 2.67 i SFI 145.4; QSO z WSJT-X sprzed trzech dni bez wartości; WSJT-X z `SFI` 150 zachowuje 150 i dostaje K i A; wpis DEBUG z pominiętym `K_INDEX`.

## 3. Dokumentacja i weryfikacja

- [x] 3.1 Uaktualnić README (mapa, progi ważności, pola w QSO, import i eksport) oraz `docs/review-schematu-adif.md`. Uruchomić `cargo test --workspace`, clippy i `openspec validate add-qso-space-weather --strict`.
