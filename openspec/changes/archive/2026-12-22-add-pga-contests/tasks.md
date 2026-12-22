# Tasks

## 1. Definicja i wymiana

- [x] 1.1 Dodać `Check::Pattern` i `Adif::Cnty` oraz pole `cnty` w `ExchangeRecord` (design D5, D6). Weryfikacja: testy obejmują `el09` → `EL09`, odrzucenie `ELO9`, `EL9` i `EL091` oraz błąd definicji przy pustym wzorze i wzorze z innym znakiem.
- [x] 1.2 Dodać `joined` w definicji i oddzielanie numeru bez odstępu w `contest/group.rs` (design D1, D3). Weryfikacja: testy na definicjach z `joined` i bez obejmują `004ACC`, `4ACC`, `004 ACC`, `4 acc`, `1000KS01`, `MA015`, wskazanie kodu dla `001KS1` i `001`, wskazanie numeru dla `KS01` oraz brak podziału `0015` przy numerze i strefie; dotychczasowe testy grup przechodzą bez zmian.
- [x] 1.3 Zmienić wynik zawodów bez mnożników (design D9). Weryfikacja: testy obu nowych scenariuszy z `contest-scoring`.

## 2. New QSO

- [x] 2.1 Składać własną grupę w polu i w `{EXCH}` jedną funkcją (design D4). Weryfikacja: testy programu na scenariuszach wymagań „Wpis grupy bez odstępu” i „Zapis własnej grupy”; testy z propozycją `MA 1` zmienione na `MA 001`, a treść nadawana na CW w dotychczasowych testach bez zmian.
- [x] 2.2 Zapisywać odebrany kod w `cnty` i dodać etykietę „Gmina (PGA)” w `pl.ftl` i `en.ftl`. Weryfikacja: testy scenariuszy „Odebrany kod gminy”, „Niepełny kod gminy” i „Profil bez kodu gminy” (brak zapisu, komunikat ze składnikiem i wpis ERROR w Dzienniku) oraz test, że zmiana tekstu wymiany w Edycji QSO nie zmienia `cnty`.

## 3. Cabrillo i definicje

- [x] 3.1 Dodać `version` i `modes` w sekcji `cabrillo` oraz łączenie grupy przy `joined` (design D7). Weryfikacja: sześć dotychczasowych plików wzorcowych nie zmienia się; testy obejmują błędną wersję i oznaczenie w definicji oraz emisję bez oznaczenia.
- [x] 3.2 Dodać `contests/pga-test.ron` i `contests/pga-digi.ron` (design D8). Weryfikacja: testy scenariuszy wymagania „Zawody PGA-TEST i PGA-DIGI”, liczniki definicji w testach zmienione z 6 na 8, `scripts/check-contests.sh contests` przechodzi.
- [x] 3.3 Dodać pliki wzorcowe `pga-test.cbr` i `pga-digi.cbr` z QSO z przykładów organizatora: SP8OOB `004KS01` i `003KS01` oraz stacja zagraniczna DL8UAA `031` i `019`. Weryfikacja: test porównuje całe pliki, a wiersze `QSO:` po zwinięciu odstępów są identyczne z przykładami poza częstotliwością; test sprawdza też wpis INFO eksportu w Dzienniku.
- [x] 3.4 Zmienić `contest_id` w `contests/spdxcontest.ron` na `SPDXContest` (design D11) i poprawić testy, które go używają. Weryfikacja: test scenariusza „Identyfikator SP DX” i niezmieniony plik wzorcowy `spdxcontest.cbr`.

## 4. Dokumentacja i sprawdzenie całości

- [x] 4.1 Opisać wpis bez odstępu, `joined`, `Pattern`, `Cnty`, `version`, `modes` i pustą listę mnożników w `docs/contest-definitions.md`, a zawody PGA, kod gminy w polu Powiat profilu i osobny profil na turę w `contests/README.md`. Poprawić zdanie, że eksport obsługuje tylko CW i SSB, oraz przykłady z `SP-DX`. Weryfikacja: przykład z dokumentu wczytuje się bez błędu.
- [x] 4.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-pga-contests --strict`. Weryfikacja: wszystkie trzy przechodzą.
- [x] 4.3 Użytkownik sprawdza plik PGA-TEST albo PGA-DIGI funkcją „Testuj log” w robocie PGA-ZAWODY. Weryfikacja: robot odczytuje wszystkie QSO, znak, zawody i kategorię bez błędów.
