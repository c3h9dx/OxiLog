# Tasks

## 1. Mnożniki

- [x] 1.1 Dodać `other` i `except` w `Multiplier` i odrzucanie nieznanych pól (design D1), z opisem w `docs/contest-definitions.md`. Weryfikacja: testy scenariuszy wymagania „Zawężenie mnożnika”, w tym nieznany kraj, `except` małymi literami, `except` przy `Dxcc` jako błąd i wpis WARN w Dzienniku dla pliku z literówką; dotychczasowe testy wyniku przechodzą bez zmian.
- [x] 1.2 Dodać mnożnik `Prefix` (design D2) z etykietą „Prefiks” w `pl.ftl` i `en.ftl` i opisem w dokumentacji; usunąć prefiksy z listy rzeczy niemożliwych do zapisania. Weryfikacja: testy znaków ze scenariusza „Prefiksy znaków” oraz 9A1A, 3Z0X, PA/ON4UN, ON4UN/QRP, ON4UN/MM i znaku bez cyfry; test programu dla scenariusza „Prefiks przed zapisem QSO”; test oznaczenia mnożnika na spocie.

## 2. REF

- [x] 2.1 Dodać `contests/ref-cw.ron` i `contests/ref-ssb.ron` (design D3, D4, D6), etykietę „Departament” i opis w `contests/README.md`. Weryfikacja: testy scenariuszy wymagania „Zawody REF” z wpisem ERROR w Dzienniku dla złego departamentu; test, że `00` i `FM` nie trafiają do `STATE`; test, że każdy departament jest na liście ADIF dla Francji albo Korsyki.
- [x] 2.2 Dodać pliki wzorcowe `ref-cw.cbr` i `ref-ssb.cbr`. Weryfikacja: wiersze QSO z przykładu organizatora (K3ZO z F6KQV, F6DQZ, F5KEE, TM5Z, F5SDH, F5NQL) są po zwinięciu odstępów identyczne, a całe pliki zgadzają się ze wzorcowymi.

## 3. UBA DX

- [x] 3.1 Dodać `contests/uba-dx-cw.ron` i `contests/uba-dx-ssb.ron` (design D3, D5, D6), etykietę „Sekcja UBA” dla pola `uba_section` i opis w `contests/README.md` z premią procentową i zasadą prefiksów. Weryfikacja: testy scenariuszy wymagania „Zawody UBA DX”; test przeniesienia ręcznie wpisanej sekcji na następne QSO; porównanie 84 sekcji i 41 krajów UE z regulaminem.
- [x] 3.2 Dodać pliki wzorcowe `uba-dx-cw.cbr` i `uba-dx-ssb.cbr`. Weryfikacja: wiersze z przykładu w regulaminie (ON9TT z OP4K i SV1BJW) są po zwinięciu odstępów identyczne; testy `CATEGORY-TIME`, braku EMAIL z wpisem WARN i udanego eksportu z wpisem INFO w Dzienniku.

## 4. Całość

- [x] 4.1 Zmienić liczniki definicji w testach z 8 na 12 i listy zawodów w `README.md`. Weryfikacja: `scripts/check-contests.sh contests` podaje 12 definicji.
- [x] 4.2 Uruchomić testy wszystkich pakietów, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-uba-ref-contests --strict`. Weryfikacja: wszystko przechodzi, a przykłady z dokumentacji wczytują się bez błędu.
- [ ] 4.3 Użytkownik sprawdza w programie QSO i eksport w REF CW i UBA DX. Weryfikacja: wynik w oknie Contest i plik Cabrillo zgadzają się z wpisanymi łącznościami.
