# Zadania

## 1. Odczyt CC11

- [x] 1.1 Dodać w `crates/core/src/spot.rs` odczyt CC11 i `SpotFormat` zwracany razem ze spotem (D1, D5). Weryfikacja: testy linii w układzie DXSpidera i GoClustera, daty ze spacją (` 1-Jan-2027`), pustych pól na końcu, przyrostków `-12` i `-#`, `^` w komentarzu i linii uszkodzonej; ten sam spot w obu formatach daje jeden wpis `SpotList`; istniejące testy zwykłego tekstu przechodzą.

- [x] 1.2 Dodać do spotu lokatory, stany, kraje, strefy i węzeł z CC11 oraz lokator zgłaszającego ze zwykłego tekstu (D1). Weryfikacja: testy pól pełnych i pustych, lokatora małymi literami i niepoprawnego oraz słowa po godzinie, które jest lokatorem, strefą albo stanem.
- [x] 1.3 Uzupełniać dane przy powtórzeniu w `SpotList::add` i odświeżać oznaczenia zmienionego spotu (D7). Weryfikacja: testy scenariuszy wymagania „Łączenie danych spotu z kilku serwerów” w obu kolejnościach, innego komentarza i ponownego oznaczenia SOTA.

## 2. Polecenia po zalogowaniu

- [x] 2.1 Dodać `login_commands` z wartością domyślną i podziałem na polecenia (D2) oraz pole na karcie Cluster z objaśnieniem zapisu `\n` i tekstami w `pl.ftl` i `en.ftl`. Weryfikacja: testy podziału (dosłowne `\n`, prawdziwy koniec linii, puste części), scenariusze wymagania „Domyślne polecenia po zalogowaniu” i edycja pola bez zerwania połączenia.
- [x] 2.2 Dodać zdarzenie `AcceptsCommands` w `session` (D3) i wysyłanie poleceń z wpisem w konsoli oraz wpisem INFO (D4, D6). Weryfikacja: testy na lokalnym serwerze TCP dla scenariuszy wymagań „Polecenia po zalogowaniu” i „Moment wysłania poleceń po zalogowaniu”, w tym echa znaku; test wpisu INFO bez treści poleceń; istniejące testy logowania i spotów przechodzą.

## 3. Format w dymku

- [x] 3.1 Przekazać format w `Received`, zapamiętać go w `ClusterConn` i pokazać w dymku nad nazwą serwera, z wpisem DEBUG przy zmianie (D5, D6). Weryfikacja: testy scenariuszy wymagania „Format spotów w dymku serwera” na prawdziwym widoku, po polsku i angielsku, oraz scenariusza „Rozpoznany format”; położenie nazw na pasku się nie zmienia.
- [x] 3.2 Opisać w `README.md` CC11, pole poleceń, dymek serwera i nowe wpisy Dziennika oraz poprawić zdanie, że program sam wysyła serwerowi tylko znak. Weryfikacja: opis zgadza się z nazwami w programie.

## 4. Dymek spotu

- [x] 4.1 Przygotować treść dymka: dane spotu, kraje, strefy, kierunek i oznaczenia, z tekstami w `pl.ftl` i `en.ftl` (D8). Weryfikacja: testy scenariuszy wymagań „Kraj i strefy w dymku spotu”, „Kierunek i odległość w dymku spotu” i „Oznaczenia wiersza w dymku spotu” oraz treści dla zwykłego tekstu, CC11 i WSJT-X, po polsku i angielsku.
- [x] 4.2 Pokazać dymek nad wierszem tabeli (D8). Weryfikacja: testy scenariuszy wymagania „Dymek spotu” na prawdziwym widoku, w tym klik, dwuklik, przewijanie i menu przy otwartym dymku; istniejące testy tabeli spotów przechodzą.
- [x] 4.3 Opisać dymek spotu i łączenie danych w `README.md`. Weryfikacja: opis zgadza się z programem.

## 5. Sprawdzenie całości

- [x] 5.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-cluster-cc11 --strict`. Weryfikacja: wszystkie trzy przechodzą.
- [x] 5.2 Sprawdzić ręcznie z operatorem połączenie z GB7DJK, z węzłem GoCluster i z clustrem SOTA. Weryfikacja: na dwóch pierwszych dymek podaje CC11, a w tabeli po połączeniu są spoty z `sh/dx 5`; cluster SOTA działa jak dotąd; prawdziwe linie CC11 zgadzają się z układem w `design.md`, a dymek spotu jest czytelny w obu motywach.
