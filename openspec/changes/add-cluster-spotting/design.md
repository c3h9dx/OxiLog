# Projekt

## Context

Zadanie połączenia w `cluster.rs` przyjmuje `ClusterCommand::Send` i wysyła linię tekstu. Stan `Connected` zgłasza zaraz po połączeniu TCP, przed wysłaniem znaku logowania, a `session` przyjmuje polecenia także przed zalogowaniem. Polecenie wysłane w trakcie łączenia przepada bez śladu.

Po zapisie QSO `Kind::QsoSaved` w `state.rs` czyści pola łączności. Okna dialogowe okna głównego są w `main_dialogs.rs`, wspólne dla obu trybów okien.

## Goals / Non-Goals

**Goals:**

- Spot nigdy nie trafia do serwera jako odpowiedź na pytanie o znak.
- Program nie zgłasza wysłania spotu, który przepadł.
- Jedna reguła wyboru serwera dla pogrubienia, przycisku i okna Spot.

**Non-Goals:**

- Zmiana działania poleceń z konsoli.
- Potwierdzenie, że serwer przyjął spot: odpowiedzi serwerów nie mają wspólnego formatu.

## Decisions

### D1. Gotowość serwera

Zadanie zgłasza nowe zdarzenie `LoggedIn` po udanym wysłaniu znaku logowania. `ClusterConn` dostaje `logged_in`, zerowane przy każdej zmianie `Status`. Zielona ikonka zostaje bez zmian i nadal oznacza połączenie TCP.

To znaczy „znak wysłany”, a nie „serwer przyjął logowanie”, bo wspólnego potwierdzenia nie ma.

### D2. Wybór serwera

- `ClusterServer.no_spots: bool` (domyślnie `false`, w domyślnej liście `true` dla SOTA).
- `ClusterSettings.spot_server: Option<u32>`: wybór ręczny, zapisywany w ustawieniach.
- `App::spot_server()` zwraca wybrany serwer, jeśli jest zalogowany i bez `no_spots`, a w przeciwnym razie pierwszy taki z listy.

Wynik jest liczony przy każdym rysowaniu i wysłaniu, a nie zapamiętywany, więc zmiana serwera nie wymaga osobnej obsługi. Wybór ręczny zostaje przy rozłączeniu i wraca razem z serwerem. Usunięcie serwera kasuje wybór, bo `add` może nadać ten sam numer nowemu serwerowi.

Odrzucone: flaga „wysyłaj spoty do tego serwera”, bo wymaga konfiguracji i nie ma zastępstwa przy rozłączeniu.

### D3. Wysłanie z wynikiem

Osobne polecenie `ClusterCommand::Spot` z numerem próby i zdarzenia `SpotSent` albo `SpotFailed`. Zadanie zapisuje linię tylko po zalogowaniu; przed nim, w trakcie łączenia, w przerwie między próbami i przy błędzie zapisu zgłasza `SpotFailed`. Usunięcie albo zastąpienie połączenia w `App` też kończy oczekującą próbę niepowodzeniem, bo zdarzenia starego zadania już nie przyjdą.

Okno czeka na wynik z nieaktywnym „Wyślij”. Po sukcesie się zamyka, po niepowodzeniu zostaje z danymi i błędem. Ponowienie idzie do serwera aktywnego w tej chwili. Program sam nie ponawia, bo po błędzie zapisu nie wiadomo, czy linia dotarła. Wynik z innym numerem próby niż oczekiwany nie zmienia okna, ale trafia do Dziennika.

Odrzucone: użycie `Send`, bo przepada bez informacji i może trafić w pytanie o znak.

### D4. Treść

Funkcje w `crates/core/src/spot.rs`, bez sieci i interfejsu:

- linia `dx <kHz> <znak> <komentarz>`, częstotliwość z kropką i jednym miejscem po przecinku;
- komentarz: emisja, potem niepuste referencje w kolejności SOTA, POTA, WWFF, IOTA, każda z nazwą programu, np. `CW SOTA OK/KR-001`. Emisję i referencję SOTA w tym zapisie rozpoznaje własny parser.

Sprawdzenie przed wysłaniem: poprawny znak, częstotliwość w paśmie krótkofalarskim, komentarz tylko z drukowalnych znaków ASCII. Znaki sterujące, w tym koniec linii, pozwoliłyby dopisać drugie polecenie, a kodowanie innych znaków zależy od serwera.

### D5. Okno i dane

`MainDialog::Spot` z własnym stanem: znak, częstotliwość, komentarz, oczekująca próba, błąd. Dane są kopiowane przy otwarciu, więc późniejsze zmiany w New QSO i odczyty z radia ich nie ruszają. Serwer i znak zgłaszającego pochodzą na bieżąco z `spot_server()`. Kursor stoi w komentarzu.

Ostatnie QSO zapamiętuje obsługa `Kind::QsoSaved` w stanie logu, zanim wyczyści pola. Znika więc razem z zamknięciem logu. Nie bierzemy ostatniego wiersza logu: przy synchronizacji może to być QSO innego stanowiska, a po imporcie bardzo stare.

### D6. Polecenie i skrót

`Command::SendSpot` w menu Log, bo skrót na macOS wymaga pozycji menu. Przycisk w New QSO stoi obok Zapisz. Bez serwera przycisk jest nieaktywny z przyczyną w dymku, a skrót i menu podają ją na pasku stanu. Przy innym otwartym oknie dialogowym polecenie nic nie robi, a przy otwartym oknie Spot przenosi je na wierzch bez zmiany danych.

### D7. Pasek serwerów

Etykieta każdego serwera ma stałą szerokość równą szerokości nazwy pogrubionej, więc zmiana aktywnego serwera nie przesuwa paska. Menu serwera używa elementów menu tabeli spotów (`RightClickArea`, `menu_at`, `menu_catcher`), ale ma osobny stan z numerem serwera. Otwarcie jednego menu zamyka drugie.

## Risks / Trade-offs

- [Serwer odrzuca spot: duplikat, brak rejestracji] → komunikat mówi „wysłano”, nie „opublikowano”; polecenie i odpowiedź są w konsoli tego serwera.
- [Cichy przeskok na serwer z innym znakiem logowania] → okno pokazuje bieżący serwer i znak zgłaszającego, a komunikat po wysłaniu podaje serwer.
- [Zapisane ustawienia z SOTA na początku listy] → SOTA byłaby wybrana jako pierwsza; README każe zaznaczyć „Nie wysyłaj spotów”.
- [Częstotliwość odbioru została po poprzednim QSO] → okno pokazuje częstotliwość i pozwala ją poprawić.
