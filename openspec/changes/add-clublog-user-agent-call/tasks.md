# Tasks

## 1. Znak w Ustawieniach

- [ ] 1.1 Dodać `callsign` do `ClubLogSettings` z kontrolą poprawności (design D1, D2) i uzależnić od niego kompletność konta (D3). Weryfikacja: test zapisu i odczytu jawnego znaku w pliku ustawień, test wczytania pliku bez znaku oraz test poprawnych i niepoprawnych znaków.
- [ ] 1.2 Dodać w sekcji Club Log pole „Znak właściciela tokenu” z opisem oraz wskazanie braku i błędu znaku, z tekstami w `pl.ftl` i `en.ftl`. Weryfikacja: testy scenariuszy „Brak tokenu”, „Brak znaku właściciela”, „Wpisanie znaku” i „Niepoprawny znak”.

## 2. Znak w zapytaniach

- [ ] 2.1 Ustawiać `User-Agent` ze znakiem w zapytaniach POST i GET do Club Log, tą samą funkcją co we wpisach Dziennika (design D4, D5). Weryfikacja: testy zbudowanych zapytań obu rodzajów z jedną wartością `User-Agent`, scenariuszy „Wysyłka QSO innego znaku stacji”, „Znak w Dzienniku” i „Inny serwis” oraz wpisów zamówień OQRS.
- [ ] 2.2 Poprawić `docs/club-log.md`: pola konta, nagłówki, przykłady wpisów i powód podawania znaku. Weryfikacja: dokument zgodny ze spec `club-log`.

## 3. Sprawdzenie całości

- [ ] 3.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-clublog-user-agent-call --strict`. Weryfikacja: wszystko przechodzi.
- [ ] 3.2 Ręcznie, z tokenem testowym Club Log: wpisać znak, wysłać QSO i sprawdzić wpis DEBUG (`--debug`). Weryfikacja: operator potwierdza `User-Agent` ze swoim znakiem i odpowiedź HTTP 200.
