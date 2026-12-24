# Projekt

## Context

`session` w `cluster.rs` wysyła znak po pytaniu serwera albo po 3 s i zgłasza `LoggedIn`. Nie wie, czy serwer przyjął znak ani czy nie zapyta jeszcze o hasło. `parse_line` w `spot.rs` czyta `DX de …` i wiersze `sh/dx`. Zmiana `ClusterTarget` oznacza nowe połączenie.

Układ CC11 jest ustalony na podstawie kodu DXSpidera (`VE7CC.pm`) i dokumentacji GoClustera, bez próby na żywym serwerze:

```
CC11^kHz^DX^data^HHMMZ^komentarz^zgłaszający^DXCC DX^DXCC zgł.^węzeł^ITU DX^CQ DX^ITU zgł.^CQ zgł.^stan DX^stan zgł.^kraj DX^kraj zgł.^lokator DX^lokator zgł.
```

## Goals / Non-Goals

**Goals:**

- Serwer bez CC11 działa jak dotąd, bez żadnego ustawienia.
- Polecenia nie trafiają w pytanie o znak ani o hasło.

**Non-Goals:**

- Ustalanie formatu z odpowiedzi na `set/ve7cc` albo z linii `Capabilities`. Odpowiedź zależy od języka konta, a GoCluster nie wysyła `Capabilities`.

## Decisions

### D1. Odczyt CC11

`parse_line` rozpoznaje linię po `CC11^`. Wymaga pierwszych siedmiu pól, a dalsze mogą nie istnieć, więc krótsze i dłuższe odmiany też działają. Numery krajów, jeśli są, muszą być liczbami: po `^` w komentarzu w ich miejscu wypada znak albo tekst i linia odpada. Spot powstaje we wspólnym `build`, dlatego emisja, SOTA i sprawdzenie znaków są takie same jak w zwykłym tekście. Czas pochodzi z daty i godziny w linii; dzień może mieć spację na początku.

Przyrostek numeryczny zgłaszającego (`VE7XYZ-12`) jest usuwany. DXSpider usuwa go w obu formatach, a GoCluster w CC11 zostawia, więc bez tego ten sam spot z dwóch serwerów byłby na liście dwa razy.

Spot dostaje dodatkowe dane DX i zgłaszającego: lokator, stan, nazwę kraju i strefy, oraz węzeł źródłowy. Numery krajów pomijamy, bo znaczą na obu serwerach co innego. Lokator małymi literami (GoCluster) oznacza wyliczony, więc jest zapamiętywany jako przybliżony. Niepoprawny lokator przepada, a spot zostaje.

W zwykłym tekście słowo po godzinie jest lokatorem zgłaszającego, jeśli ma postać lokatora. Może tam stać także strefa albo stan, ale strefy CQ i ITU nie da się odróżnić, więc innych wartości nie używamy.

### D2. Zapis poleceń

`ClusterServer.login_commands: String`, domyślnie `set/ve7cc\nsh/dx 5` z dosłownym `\n` (ukośnik i litera). Pole ustawień jest jednowierszowe i pokazuje dokładnie ten zapis. Podział następuje przy wysłaniu: po dosłownym `\n` i po prawdziwym końcu linii. Puste części odpadają, a znaki sterujące są usuwane. Innych sekwencji z ukośnikiem program nie zmienia.

`#[serde(default)]` na strukturze daje tę wartość także serwerom z zapisanych ustawień.

Odrzucone: pole wielowierszowe. Zajęłoby więcej miejsca, a zapis z `\n` jest tym, o który prosił użytkownik.

### D3. Kiedy wysłać

Zadanie po wysłaniu znaku zgłasza raz na połączenie nowe zdarzenie `AcceptsCommands`, gdy:

- przyszła pełna, niepusta linia inna niż echo znaku, a niezakończony fragment nie jest pytaniem o znak ani hasło, albo
- minęły 3 s od wysłania znaku i nie ma takiego pytania.

Przy pytaniu o hasło program czeka. Gdy operator poda je w konsoli, następna linia serwera spełni pierwszy warunek. `LoggedIn` i wysyłanie spotów zostają bez zmian.

### D4. Kto wysyła

Na `AcceptsCommands` aplikacja bierze bieżącą wartość pola, wysyła każde polecenie jako `ClusterCommand::Send` i dopisuje je do konsoli serwera ze znakiem `>`, jak polecenia operatora. Pole nie należy do `ClusterTarget`, więc jego edycja nie zrywa połączenia i działa od następnego.

Odrzucone: przekazanie poleceń do zadania w `ClusterTarget`. Każda litera wpisana w pole zaczynałaby połączenie od nowa.

### D5. Format w dymku

`parse_line` zwraca spot razem z `SpotFormat` (`Text` albo `Cc11`), a `Received` niesie format ostatniego spotu z odczytu. `ClusterConn` pamięta go do utraty połączenia. Liczą się także odpowiedzi `sh/dx`.

Dymek ma każdy połączony serwer: „Format spotów: zwykły tekst”, „Format spotów: CC11” albo „Format spotów: jeszcze nieznany”. Przy serwerze do spotów jest pod nim dotychczasowy tekst z `add-cluster-spotting`. Dymek ikonki stanu się nie zmienia.

### D6. Dziennik

Wpis INFO podaje tylko liczbę poleceń, bo operator może wpisać w pole hasło. Zmiana formatu to wpis DEBUG. Oba trafiają tylko do Dziennika, więc są po angielsku.

### D7. Łączenie powtórzeń

`SpotList::add` przy powtórzeniu dopisuje dziś tylko źródło. Teraz uzupełnia też puste dane dodatkowe, a komentarz zastępuje, gdy znany jest początkiem nowego. Po zmianie komentarza emisja z komentarza i referencja SOTA są ustalane od nowa. Inny komentarz nie zastępuje pierwszego. Dane już znane nie są nadpisywane, poza lokatorem przybliżonym, który ustępuje dokładnemu.

Numer spotu zostaje, a `spot_marks` pamięta oznaczenia według numeru, więc po zmianie emisji albo SOTA trzeba usunąć oznaczenie tego spotu, żeby powstało od nowa.

### D8. Dymek spotu

Każdy widoczny wiersz jest otoczony `tooltip` z iced, z opóźnieniem 500 ms, przy kursorze i w granicach okna. Treść powstaje przy rysowaniu tylko dla widocznych wierszy, więc zawsze należy do wiersza pod kursorem, także gdy nowy spot przesunie listę. Dymek nie przyjmuje kliknięć. Przy otwartym menu tabeli albo serwera wierszy nie otacza treść dymka, ale budowa drzewa widżetów zostaje ta sama, żeby nie zgubić przewinięcia.

Odrzucone: zapamiętywanie numeru wskazanego spotu. Po przesunięciu listy pod nieruchomym kursorem dymek opisywałby inny wiersz.

Kolejność treści:

1. znak DX, częstotliwość, pasmo, emisja (z dopiskiem, gdy ustalona z częstotliwości);
2. data i godzina UTC oraz wiek;
3. referencja SOTA (komentarz jest tylko w tabeli);
4. DX: kraj, kontynent, strefy CQ i ITU, stan, lokator, azymut i odległość;
5. zgłaszający: znak, kraj, kontynent, strefy, stan, lokator;
6. serwery i węzeł źródłowy;
7. znaczenie oznaczeń wiersza.

Kraj, kontynent i strefy pochodzą z listy krajów programu (`CtyList::lookup`), a bez niej z CC11. Azymut i odległość liczy `geo::bearing_distance` od własnej pozycji używanej przez Mapę do lokatora DX, a bez niego do środka kraju. Wynik ze środka kraju albo lokatora przybliżonego ma „≈”, jak w New QSO. Oznaczenia bierze `spot_look`, wspólne z kolorami tabeli.

## Risks / Trade-offs

- [Prawdziwe linie CC11 różnią się od kodu] → testy na liniach z obu projektów i ręczne sprawdzenie na żywych serwerach.
- [Znak `^` w komentarzu przesuwa pola] → spot bez liczb w polach krajów odpada, a linia zostaje w konsoli.
- [Pytanie o hasło przychodzi w osobnym odczycie po zwykłej linii] → pierwsze polecenie mogłoby trafić w to pytanie; operator może wtedy wyczyścić pole.
- [Dymek zasłania sąsiednie wiersze] → opóźnienie 500 ms i brak reakcji na kliknięcia; szybkie przeglądanie listy go nie wywołuje.
- [Lokator węzła dotyczy stałego QTH, a stacja nadaje jako `/P`] → dymek pokazuje dane serwera; kierunek jest orientacyjny.
- [Serwer nie zna `set/ve7cc`] → odpowiada błędem widocznym w konsoli i dalej wysyła zwykły tekst.
