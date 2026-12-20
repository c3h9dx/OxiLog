# Tasks

## 1. Spike tqsllib (punkt decyzji)

- [ ] 1.1 Sprawdzić licencję tqsllib (TrustedQSL) pod kątem ładowania z zainstalowanego TQSL i dystrybucji razem z OxiLog. Weryfikacja: notatka w `docs/lotw-tqsllib.md` z licencją i wnioskiem dla wariantów (a) i (b) z design D1.
- [ ] 1.2 Na macOS, Windows i Linux załadować tqsllib z zainstalowanego TQSL (wariant a) albo, gdzie się nie da, zbudować ją ze źródeł (wariant b). Odczytać wersję i lokalizacje stacji. Weryfikacja: notatka w `docs/lotw-tqsllib.md` z wariantem, ścieżką biblioteki i wersją dla każdego systemu oraz uruchomiony na każdym systemie przykład, który wypisuje listę lokalizacji.
- [ ] 1.3 Podpisać jedno QSO certyfikatem testowym, z bazą duplikatów i wycofaniem (`tqsl_converterRollBack`), i sprawdzić, że ponowny podpis po wycofaniu się udaje (design D3). Weryfikacja: przykład z 1.2 tworzy plik `.tq8`, a notatka opisuje wynik na każdym systemie. Gdy któryś system zawodzi w obu wariantach, wrócić do planowania przed grupą 2.
- [ ] 1.4 Przed implementacją protokołu potwierdzić w aktualnej dokumentacji serwisu adresy, parametry i treści odpowiedzi podane w design (spisane z pamięci podczas planowania) i zapisać próbki odpowiedzi do katalogu danych testowych. Rozbieżności nanieść na design.md. Dotyczy `lotw/upload` (znaczniki `.UPL.`), `lotwreport.adi` i jego parametrów (design D4, D5). Weryfikacja: próbki w `crates/app/tests/data/lotw/` i design D4–D5 zgodny z dokumentacją LoTW.

## 2. Crate `tqsl`

- [ ] 2.1 Utworzyć `crates/tqsl` z bezpiecznym interfejsem z design D2 (wariant wybrany w spike'u) i jednym wątkiem roboczym dla wywołań tqsllib. Weryfikacja: testy jednostkowe na atrapie biblioteki (tryb testowy bez tqsllib) oraz test integracyjny `#[ignore]`, uruchamiany ręcznie z TQSL, który odczytuje lokalizacje.
- [ ] 2.2 Zaimplementować `sign` z hasłem klucza przez wywołanie zwrotne, wynikiem dla każdego QSO oraz `commit` i `rollback` bazy duplikatów. Weryfikacja: test integracyjny `#[ignore]` z certyfikatem testowym dla podpisu, wyniku „już wysłane” przy drugim podpisie i ponownego podpisu po `rollback`.

## 3. Sekcja LoTW w Ustawieniach

- [ ] 3.1 Dodać `ServiceId::Lotw`, ustawienia (login, hasło `Secret`, nazwa lokalizacji, hasło klucza `Secret`) i sekcję LoTW z listą lokalizacji z tqsllib oraz komunikatami o braku TQSL, certyfikatu albo lokalizacji, z tekstami w `pl.ftl` i `en.ftl`. Weryfikacja: test kompletności tłumaczeń i testy stanu aplikacji z atrapą tqsllib dla scenariuszy „Wybór lokalizacji” i „TQSL bez lokalizacji”.

## 4. Wysyłka

- [ ] 4.1 Sprawdzać przed podpisem okres ważności certyfikatu i pierwsze cztery znaki lokatora. Wyniki odrzuceń z przetłumaczonymi przyczynami. Weryfikacja: testy jednostkowe scenariuszy „QSO sprzed certyfikatu” i „Inny lokator” oraz QSO na granicy okresu ważności.
- [ ] 4.2 Zaimplementować `Uploader` LoTW: podpis, `POST /lotw/upload` z `upfile`, odczyt znaczników `.UPL.` i `.UPLMESSAGE.`, `commit` przy przyjęciu i `rollback` przy odrzuceniu lub błędzie sieci (design D3, D4). Weryfikacja: testy na lokalnym serwerze testowym i atrapie tqsllib dla scenariusza „Przyjęty plik”, pliku odrzuconego (stany bez zmian, `rollback` wywołany) i scenariusza „Błędne hasło klucza”.

## 5. Pobieranie raportu

- [ ] 5.1 Zaimplementować `ConfirmationSource` LoTW z `lotwreport.adi` i parametrami z design D5 oraz rozpoznaniem strony z błędnym loginem. Weryfikacja: testy na zapisanych odpowiedziach i lokalnym serwerze testowym dla scenariuszy „Nowe potwierdzenia” i „Błędny login do LoTW”, pominięcia `qso_qslsince` przy pierwszym pobraniu, nieznanej strony HTML (log bez zmian) oraz braku `password` we wpisach DEBUG.

## 6. Dziennik

- [ ] 6.1 Dodać wpisy z wymagania „Wpisy LoTW w Dzienniku”. Weryfikacja: testy na atrapie tqsllib dla wpisów INFO (wersja, liczba podpisanych), WARN (odrzucenie przed podpisem) i scenariusza „Brak tqsllib” oraz test, że żaden wpis nie zawiera hasła konta ani hasła klucza.

## 7. Sprawdzenie całości

- [ ] 7.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-lotw-sync --strict`. Weryfikacja: wszystko przechodzi.
- [ ] 7.2 Uzupełnić README o wymaganie zainstalowanego TQSL, sprawdzone wersje tqsllib i sposób przygotowania lokalizacji stacji. Weryfikacja: opis zgadza się z notatką ze spike'u.
- [ ] 7.3 Ręcznie, z prawdziwym certyfikatem LoTW, na nowym logu na każdym z trzech systemów: wysłać kilka QSO, wysłać je drugi raz (już obecne), pobrać potwierdzenia i sprawdzić raport oraz Dziennik. Weryfikacja: operator potwierdza wyniki w raporcie OxiLog i na stronie LoTW.
