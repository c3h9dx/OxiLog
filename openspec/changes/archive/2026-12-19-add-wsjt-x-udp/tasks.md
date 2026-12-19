# Zadania

## 1. Protokół i ustawienia

- [x] 1.1 Dodać kodowanie i odczyt komunikatów WSJT-X używanych przez integrację. Testami binarnymi potwierdzić zgodność `Heartbeat`, `Status`, `Decode`, `Close`, `LoggedADIF` i `HighlightCallsign` ze schematami obsługiwanymi przez wdrożenie. Sprawdzić reakcję na nieznany typ, obcy schemat, urwany komunikat i niepoprawne długości pól.
- [x] 1.2 Podłączyć lokalny odbiornik UDP, ustawienia i komunikaty PL/EN. Sprawdzić domyślną konfigurację, zmianę portu, zajęty port, ponowne uruchomienie i izolację dwóch lokalnych instancji. Opisać konfigurację HLog i WSJT-X w README.

## 2. Spoty i DXCC

- [x] 2.1 Zamieniać `Decode` na spoty ze źródłem „WSJT-X” i dodać przełącznik widoczności. Sprawdzić CQ, QRZ, wiadomość adresowaną, tryb FT8/FT4, dobór czasu przy północy, zmianę częstotliwości, brak `Status`, dekody odtworzone oraz filtrowanie spotów z jednym i kilkoma źródłami.
- [x] 2.2 Wysyłać `HighlightCallsign` do właściwego nadawcy. Testy obejmują nowy podmiot, wcześniej zaliczony podmiot, brak danych DXCC, dekod o niskiej pewności, deduplikację odpowiedzi i brak dalszego wyróżniania po zapisaniu QSO z danym podmiotem.

## 3. Zapis QSO z LoggedADIF

- [x] 3.1 Współdzielić parser ADIF i zapisać rekord z oryginalnym czasem oraz docelowym logiem i profilem z chwili odbioru. Testy obejmują aktywny profil, brak profilu, nadpisanie danych stacji, zmianę logu lub profilu w trakcie zapisu, brak otwartego logu, rekord niepoprawny, ponowienie i równoczesny odbiór tego samego rekordu.
- [x] 3.2 Podłączyć zapis do odświeżenia Logu i stanu DXCC. Test integracyjny z lokalnym nadawcą UDP potwierdza, że ukrycie spotów lub zamknięcie Clustera pozwala nadal zapisać QSO, a odebranie `QSOLogged` i `LoggedADIF` dla tej samej łączności tworzy jeden wpis. Sprawdzić współpracę z lokalnym WSJT-X oraz zapisać wersję i wynik próby.
  - Próba z lokalnym WSJT-X 3.0.2 (2026-12-19): dekody w Clusterze, wyróżnianie nowych krajów i zapis QSO z `LoggedADIF` działają.
