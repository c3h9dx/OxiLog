# Zadania

## 1. Wybór formatu

- [x] 1.1 Dodać do `ClusterServer` wybór formatu (domyślnie CC11), zmienić domyślne polecenia na `sh/dx 5` i dodać trzy przyciski `radio` z objaśnieniem na karcie Cluster, z tekstami w `pl.ftl` i `en.ftl` (D1). Weryfikacja: testy zapisu i odczytu ustawień bez nowego pola, scenariusze wymagania „Domyślne polecenia po zalogowaniu” i zmiana wyboru na prawdziwym widoku bez zerwania połączenia.
- [x] 1.2 Wysyłać polecenie formatu przed poleceniami z pola, z wpisem w konsoli i wpisem INFO (D1, D8). Weryfikacja: testy scenariuszy wymagań „Wybór formatu spotów”, „Polecenia po zalogowaniu” i „Moment wysłania poleceń po zalogowaniu”; test wpisów INFO dla trzech formatów i pustego pola, bez treści poleceń.

## 2. Odczyt JSON

- [x] 2.1 Dodać w `oxilog-core` czytnik rekordów z układem z `schema` i wbudowanym układem wersji 2 oraz `SpotFormat::Json` (D2). Weryfikacja: testy na rekordach z dokumentacji GoClustera dla scenariuszy wymagania „Spoty w formacie JSON”, wartości `null`, brakujących i dodatkowych pól oraz pól złego typu.
- [x] 2.2 Zastąpić `mode_from_freq` pochodzeniem emisji i dodać reguły dla JSON (D3). Weryfikacja: testy scenariuszy wymagań „Emisja spotu w formacie JSON” i „Emisja JSON bez podanego pochodzenia” oraz każdej wartości `modeProv`; istniejące testy emisji i granic pasm przechodzą.
- [x] 2.3 Dodać dane dodatkowe do `SpotInfo` i `StationInfo` oraz uzupełniać je i emisję przy powtórzeniu (D4, D5). Weryfikacja: testy scenariuszy wymagania „Łączenie danych spotu z kilku serwerów” w obu kolejnościach.
- [x] 2.4 Podłączyć czytnik w `session` i zamieniać rekordy na tekst konsoli (D2, D6). Weryfikacja: testy na lokalnym serwerze TCP: przejście z tekstu na JSON w jednym odczycie, rekord podzielony między odczyty, nowe połączenie bez dawnego układu oraz scenariusze wymagania „Konsola w trybie JSON”.

## 3. Dymki i Dziennik

- [x] 3.1 Pokazać JSON w dymku serwera i we wpisie DEBUG o formacie. Weryfikacja: testy scenariuszy wymagania „Format spotów w dymku serwera” i „Rozpoznany format”, po polsku i angielsku.
- [x] 3.2 Dodać dane z JSON do dymka spotu, z tekstami w `pl.ftl` i `en.ftl` (D5). Weryfikacja: testy scenariuszy wymagań „Dane z JSON w dymku spotu”, „Pochodzenie emisji w dymku spotu” i „Kraj i strefy w dymku spotu”, każdej litery pewności i klasy propagacji, po polsku i angielsku; dymek dla zwykłego tekstu, CC11 i WSJT-X się nie zmienia.

## 4. Dokumentacja

- [x] 4.1 Napisać `docs/cluster.md` według D7. Weryfikacja: przykłady trzech formatów są takie jak w testach odczytu, a nazwy pól, poleceń i tekstów zgadzają się z programem.
- [x] 4.2 Poprawić w `README.md` opis formatu spotów, poleceń po zalogowaniu, emisji, dymka i Dziennika oraz dodać odnośnik do `docs/cluster.md`. Weryfikacja: w `README.md` nie ma już `set/ve7cc` jako domyślnej wartości pola, a odnośnik działa.

## 5. Sprawdzenie całości

- [x] 5.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-cluster-json --strict`. Weryfikacja: wszystkie trzy przechodzą.
- [x] 5.2 Sprawdzić ręcznie z operatorem węzeł GoCluster w JSON, CC11 i DX oraz GB7DJK z wybranym JSON. Weryfikacja: dymek serwera na GoClusterze podaje wybrany format, tabela ma spoty z `sh/dx 5`, prawdziwe rekordy zgadzają się z układem w `design.md`, konsola jest czytelna, wysłanie spotu w trybie JSON pokazuje odpowiedź serwera, a GB7DJK działa w zwykłym tekście.

## Workflow follow-up

- Przed archiwizacją tej zmiany zarchiwizować `add-cluster-spotting` i `add-cluster-cc11`, bo ta zmiana poprawia ich wymagania.
