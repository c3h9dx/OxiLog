# Zadania

## 1. Treść spotu i połączenie

- [x] 1.1 Dodać w `crates/core/src/spot.rs` budowanie komentarza i linii `dx` ze sprawdzeniem pól (D4). Weryfikacja: testy komentarza z emisją i referencjami, zaokrąglenia częstotliwości, pustego komentarza, odrzucenia złego znaku, częstotliwości poza pasmem, znaków sterujących i liter spoza ASCII; komentarz `CW SOTA OK/KR-001` odczytany przez parser daje tę samą emisję i referencję.
- [x] 1.2 Dodać w `cluster.rs` zdarzenie `LoggedIn` oraz polecenie `Spot` ze zdarzeniami `SpotSent` i `SpotFailed` (D1, D3). Weryfikacja: testy na lokalnym serwerze TCP: spot po zalogowaniu dociera jako jedna linia; spot przed zalogowaniem, w trakcie łączenia i w przerwie między próbami kończy się `SpotFailed` i nie dociera do serwera; istniejące testy poleceń z konsoli przechodzą.

## 2. Serwer do spotów

- [x] 2.1 Dodać `no_spots`, `spot_server` i `App::spot_server()` (D2), a na karcie Cluster opcję „Nie wysyłaj spotów” z uwagą o serwerach SOTA i tekstami w `pl.ftl` i `en.ftl`. Weryfikacja: testy scenariuszy wymagań „Serwer do spotów” i „Opcja »Nie wysyłaj spotów«”, zapisu i odczytu ustawień, odczytu ustawień bez nowych pól oraz skasowania wyboru po usunięciu serwera.
- [x] 2.2 Pogrubić aktywny serwer w oknie Cluster, dodać dymek i menu „Wysyłaj spoty tutaj” (D7). Weryfikacja: testy scenariuszy wymagań „Oznaczenie serwera do spotów”, „Ręczny wybór serwera do spotów” i „Zamykanie menu serwera” na prawdziwym widoku, w tym stałego położenia nazw.
- [x] 2.3 Opisać w `README.md` wybór serwera, opcję i to, że w istniejących ustawieniach trzeba ją zaznaczyć przy serwerze SOTA. Weryfikacja: nazwy zgadzają się z programem.

## 3. Okno Spot

- [x] 3.1 Zapamiętać ostatnie QSO zapisane w New QSO i przygotować dane okna z wpisu albo z tego QSO (D5). Weryfikacja: testy scenariuszy wymagań „Dane spotu z New QSO” i „Częstotliwość spotu przy pracy split”; QSO z WSJT-X, importu i synchronizacji nie zmieniają podpowiedzi.
- [x] 3.2 Dodać `MainDialog::Spot` z wysyłaniem, oczekiwaniem na wynik, błędami, linią w konsoli i wpisami w Dzienniku (D3, D5). Weryfikacja: testy scenariuszy wymagań „Okno Spot”, „Sprawdzenie spotu przed wysłaniem”, „Brak serwera do spotów”, „Nieudane wysłanie spotu”, „Spot w konsoli serwera” i „Spoty w Dzienniku”, rozłączenie przez operatora przy oczekującym spocie oraz oba tryby okien.
- [x] 3.3 Dodać `Command::SendSpot`: przyciski w obu układach New QSO, pozycję w menu Log na pasku i w menu macOS oraz skrót Ctrl+P / Cmd+P (D6). Weryfikacja: testy scenariuszy wymagań „Polecenie Spot”, „Polecenie Spot bez serwera” i „Układ Contest”; polecenie przy innym oknie dialogowym nic nie zmienia.
- [x] 3.4 Opisać w `README.md` okno Spot, źródło danych, skrót i nowe wpisy Dziennika. Weryfikacja: opis zgadza się z programem.

## 4. Sprawdzenie całości

- [x] 4.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-cluster-spotting --strict`. Weryfikacja: wszystkie trzy przechodzą.
- [x] 4.2 Sprawdzić ręcznie z operatorem na prawdziwym węźle DXSpider wysłanie jednego prawdziwego spotu, za jego zgodą, bo spot jest publiczny. Weryfikacja: spot wraca do tabeli z właściwym znakiem, częstotliwością i komentarzem.
