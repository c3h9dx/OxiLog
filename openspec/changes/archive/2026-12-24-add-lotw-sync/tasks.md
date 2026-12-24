# Tasks

## 1. Spike tqsllib (punkt decyzji)

- [x] 1.1 Sprawdzić licencję tqsllib (TrustedQSL) pod kątem ładowania z zainstalowanego TQSL i dystrybucji razem z OxiLog. Weryfikacja: notatka w `docs/lotw-tqsllib.md` z licencją i wnioskiem dla wariantów (a) i (b) z design D1.
- [x] 1.2 Na macOS i Linux załadować tqsllib z zainstalowanego TQSL, a na Windows sprawdzić bibliotekę (design D1; bez budowania i dołączania biblioteki). Odczytać wersję i lokalizacje stacji. Weryfikacja: notatka w `docs/lotw-tqsllib.md` ze ścieżką biblioteki i wersją dla każdego systemu oraz uruchomiony na każdym systemie przykład, który wypisuje listę lokalizacji.
- [x] 1.3 Podpisać jedno QSO certyfikatem testowym, z bazą duplikatów i wycofaniem (`tqsl_converterRollBack`), i sprawdzić, że ponowny podpis po wycofaniu się udaje (design D3). Weryfikacja: przykład z 1.2 tworzy plik `.tq8`, a notatka opisuje wynik na każdym systemie. Gdy na którymś systemie biblioteki TQSL nie da się załadować, wrócić do planowania dla tego systemu (design D1).
- [x] 1.4 Przed implementacją protokołu potwierdzić w aktualnej dokumentacji serwisu adresy, parametry i treści odpowiedzi podane w design (spisane z pamięci podczas planowania) i zapisać próbki odpowiedzi do katalogu danych testowych. Rozbieżności nanieść na design.md. Dotyczy `lotw/upload` (znaczniki `.UPL.`), `lotwreport.adi` i jego parametrów (design D4, D5). Weryfikacja: próbki w `crates/app/tests/data/lotw/` i design D4–D5 zgodny z dokumentacją LoTW.
- [x] 1.5 Na Windows uruchomić `tqsl.exe -v` oraz `tqsl.exe -x -d -u -a compliant -f report -l <lokalizacja> -t diag.txt plik.adi` (design D6) dla pliku z jednym QSO wysłanym już wcześniej i dla pliku z błędną lokalizacją; bez wysyłki nowych QSO. Weryfikacja: notatka w `docs/lotw-tqsllib.md` z kodami wyjścia, zawartością `diag.txt` i informacją, czy pojawiło się jakieś okno.

## 2. Crate `tqsl`

- [x] 2.1 Utworzyć `crates/tqsl` z bezpiecznym interfejsem z design D2 i odczytem lokalizacji i certyfikatów z plików TQSL (D7), szukaniem biblioteki zainstalowanego TQSL według ścieżek z D1 (katalog wskazany w ustawieniach albo typowe miejsca) i jednym wątkiem roboczym dla wywołań tqsllib. Weryfikacja: testy jednostkowe na atrapie biblioteki (tryb testowy bez tqsllib), testy odczytu `station_data` i `certs/user` na próbkach (bez kluczy prywatnych) oraz test integracyjny `#[ignore]`, uruchamiany ręcznie z TQSL, który odczytuje lokalizacje.
- [x] 2.2 Zaimplementować `sign` z hasłem klucza przez wywołanie zwrotne, wynikiem dla każdego QSO oraz `commit` i `rollback` bazy duplikatów. Weryfikacja: test integracyjny `#[ignore]` z certyfikatem testowym dla podpisu, wyniku „już wysłane” przy drugim podpisie i ponownego podpisu po `rollback`.

- [x] 2.3 Zaimplementować ścieżkę `Cli` dla Windows (design D6): plik ADIF, uruchomienie `tqsl.exe`, mapowanie kodów wyjścia, treść błędu z pliku `-t`. Weryfikacja: testy z atrapą `tqsl` (skrypt zwracający kolejne kody 0, 2, 8, 9, 11, 14, 15) dla stanów QSO i raportu oraz test, że polecenie w Dzienniku nie zawiera hasła.
- [x] 2.4 Na Windows ustalać wynik każdego QSO z wyjścia `tqsl` (design D6): bloki pominiętych rekordów ze stderr i klucze `Duplicate QSO dupekey=` z pliku `-t`; duplikat „już obecne”, odrzucone zostaje do wysłania z przyczyną od TQSL, przy kodzie 8 QSO bez opisu zostaje do wysłania. Weryfikacja: test odczytu na wyjściu TQSL 2.8.8 ze spike'u 1.5 i test wysyłki z atrapą `tqsl` dla kodów 9 i 8.

## 3. Sekcja LoTW w Ustawieniach

- [x] 3.1 Dodać `ServiceId::Lotw`, ustawienia (login, hasło `Secret`, nazwa lokalizacji, hasło klucza `Secret`, katalog TQSL z wyborem katalogu, design D1) i sekcję LoTW z listą lokalizacji z tqsllib oraz komunikatami o braku TQSL, certyfikatu albo lokalizacji, z tekstami w `pl.ftl` i `en.ftl`. Weryfikacja: test kompletności tłumaczeń i testy stanu aplikacji z atrapą tqsllib dla scenariuszy „Wybór lokalizacji”, „TQSL bez lokalizacji”, „Brak TQSL w systemie”, „TQSL w nietypowym katalogu” i „Katalog bez TQSL”.

- [x] 3.2 Zastąpić wybór lokalizacji w sekcji LoTW listą lokalizacji TQSL tylko do odczytu (nazwa, znak, lokator, DXCC, CQ, ITU, IOTA, stan certyfikatu) i usunąć z ustawień nazwę lokalizacji i znak stacji konta; odczyt `CQZ`, `ITUZ`, `IOTA` oraz pól stanu i powiatu z `station_data` (design D7). Weryfikacja: test odczytu nowych pól na próbkach i test stanu aplikacji dla scenariusza „Lista lokalizacji”; testy z 3.1 bez scenariusza „Wybór lokalizacji”.

## 4. Wysyłka

- [x] 4.1 Sprawdzać przed podpisem okres ważności certyfikatu i pierwsze cztery znaki lokatora. Wyniki odrzuceń z przetłumaczonymi przyczynami. Weryfikacja: testy jednostkowe scenariuszy „QSO sprzed certyfikatu” i „Inny lokator” oraz QSO na granicy okresu ważności.
- [x] 4.2 Zaimplementować `Uploader` LoTW: podpis, `POST /lotw/upload` z `upfile`, odczyt znaczników `.UPL.` i `.UPLMESSAGE.`, `commit` przy przyjęciu i `rollback` przy odrzuceniu lub błędzie sieci (design D3, D4). Weryfikacja: testy na lokalnym serwerze testowym i atrapie tqsllib dla scenariusza „Przyjęty plik”, pliku odrzuconego (stany bez zmian, `rollback` wywołany) i scenariusza „Błędne hasło klucza”.

- [x] 4.3 Zaimplementować dobór lokalizacji do QSO według reguł TQSL z wymogiem pól ustawionych w lokalizacji (design D8) i wybór certyfikatu według daty QSO (D7) w miejsce sprawdzenia lokatora z 4.1. Weryfikacja: testy jednostkowe scenariuszy „Dwie lokalizacje”, „Lokator 4-znakowy w QSO”, „Lokator 6-znakowy w QSO przy 4-znakowym w lokalizacji”, „Pole lokalizacji puste w QSO”, „Pole puste w lokalizacji”, „Brak pasującej lokalizacji” (raport grupuje kombinacje z liczbą QSO) i „Kilka pasujących lokalizacji” oraz stanu, powiatu i zamian kodów QC→PQ, NL→NF, YR→JA, YN→JN.
- [x] 4.4 Wysyłać po jednym pliku na dobraną lokalizację (`station_call: None` konta LoTW, przerwanie przez `interrupted`), przekazywać do TQSL pola `STATION_CALLSIGN` i `MY_…` w trybie „zgłaszaj” (`tqsl_setConverterQTHDetails`, `-f report`; design D2, D6). Weryfikacja: test na atrapie tqsllib i atrapie LoTW z QSO dwóch lokalizacji (dwa pliki, stany „wysłane”), z błędem drugiego pliku (QSO pierwszego „wysłane”, reszta bez zmian, `rollback` drugiego) oraz test atrapy `tqsl` z `-f report`; test `#[ignore]` z prawdziwą tqsllib, że QSO z innym `MY_GRIDSQUARE` daje błąd niezgodności lokalizacji.

## 5. Pobieranie raportu

- [x] 5.1 Zaimplementować `ConfirmationSource` LoTW z `lotwreport.adi` i parametrami z design D5 oraz rozpoznaniem strony z błędnym loginem. Weryfikacja: testy na zapisanych odpowiedziach i lokalnym serwerze testowym dla scenariuszy „Nowe potwierdzenia” i „Błędny login do LoTW”, `qso_qslsince=1900-01-01` przy pierwszym pobraniu, nieznanej strony HTML (log bez zmian) oraz braku `password` we wpisach DEBUG.

## 6. Dziennik

- [x] 6.1 Dodać wpisy z wymagania „Wpisy LoTW w Dzienniku”. Weryfikacja: testy na atrapie tqsllib dla wpisów INFO (wersja, liczba podpisanych dla każdej lokalizacji), WARN (brakująca kombinacja danych stacji z liczbą QSO, inne odrzucenie przed podpisem) i scenariusza „Brak TQSL”, wpisu ERROR z kodem wyjścia `tqsl` (atrapa z 2.3) oraz test, że żaden wpis nie zawiera hasła konta ani hasła klucza.

## 7. Sprawdzenie całości

- [x] 7.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-lotw-sync --strict`. Weryfikacja: wszystko przechodzi.
- [x] 7.2 Uzupełnić README o wymaganie zainstalowanego TQSL, sprawdzone wersje tqsllib, sposób przygotowania lokalizacji stacji i reguły doboru lokalizacji do QSO (dane stacji w profilu muszą odpowiadać lokalizacjom w TQSL). Weryfikacja: opis zgadza się z notatką ze spike'u.
- [x] 7.3 Ręcznie, z prawdziwym certyfikatem LoTW, na nowym logu na każdym z trzech systemów: wysłać kilka QSO, wysłać je drugi raz (już obecne), pobrać potwierdzenia i sprawdzić raport oraz Dziennik. Weryfikacja: operator potwierdza wyniki w raporcie OxiLog i na stronie LoTW. Wynik: macOS sprawdzony przez operatora 2026-12-22; Windows 2026-12-24: wysyłka prawdziwego QSO i pobranie potwierdzeń działają, bez okna TQSL; Linux 2026-12-24: działa tak samo. Druga wysyłka tego samego QSO dała „już obecne” na Windows i Linuksie.
