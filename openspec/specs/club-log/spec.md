# club-log Specification

## Purpose

Określa współpracę OxiLog z Club Log: konto Club Log w Ustawieniach, wysyłkę QSO paczkami przez REST API, odczyt wyników i ponowną wysyłkę QSO zmienionych po wysłaniu.

## Requirements

### Requirement: Konto Club Log
Karta Serwisy w Ustawieniach SHALL mieć sekcję Club Log z przełącznikiem i tokenem API. Token jest sekretem. Gdy brakuje tokenu, polecenia Club Log MUST być niedostępne, a sekcja SHALL wskazać brakujący token. Program MUST NOT prosić o hasło konta Club Log ani o znak logu.

#### Scenario: Brak tokenu
- **GIVEN** włączony Club Log bez tokenu
- **WHEN** użytkownik otwiera menu Synchronizacja
- **THEN** polecenie „Wyślij oczekujące do Club Log” jest niedostępne, a sekcja Club Log wskazuje brak tokenu

### Requirement: Znak stacji w wysyłce do Club Log
Program SHALL wysyłać każde oczekujące QSO do logu Club Log o znaku stacji tego QSO: nadpisanym w QSO albo z Profilu QSO. QSO bez znaku stacji program SHALL pominąć i podać ich liczbę w raporcie. Gdy Club Log odrzuci QSO, bo znaku nie ma na koncie, QSO MUST zachować stan „do wysłania”, a raport SHALL podać przyczynę.

#### Scenario: QSO dwóch znaków
- **GIVEN** konto Club Log ze znakami SP9ABC i SP9ABC/P oraz QSO do wysłania ze znakiem stacji SP9ABC i z nadpisanym znakiem SP9ABC/P
- **WHEN** użytkownik wysyła oczekujące QSO do Club Log
- **THEN** pierwsze QSO trafia do logu SP9ABC, drugie do logu SP9ABC/P, a oba mają stan „wysłane”

#### Scenario: Znak spoza konta
- **GIVEN** QSO do wysłania ze znakiem stacji, którego nie ma na koncie Club Log
- **WHEN** użytkownik wysyła oczekujące QSO do Club Log
- **THEN** QSO ma nadal stan „do wysłania”, a raport podaje przyczynę z odpowiedzi Club Log

### Requirement: Wysyłka paczkami
Program SHALL wysyłać oczekujące QSO do Club Log kolejno w paczkach po najwyżej 100 QSO i odczytać wynik każdego QSO. QSO zapisane albo poprawione przez Club Log daje „przyjęte”, duplikat daje „już obecne”, a odmowa z przyczyną daje „odrzucone”.

#### Scenario: Poprawione QSO
- **GIVEN** QSO ze stanem Club Log „zmienione po wysłaniu”
- **WHEN** użytkownik wysyła oczekujące QSO do Club Log, a Club Log odpowiada, że poprawił QSO
- **THEN** QSO ma stan Club Log „wysłane” z dzisiejszą datą

#### Scenario: Odrzucone QSO
- **GIVEN** QSO do wysłania, którego Club Log nie przyjmuje z przyczyną podaną w odpowiedzi
- **WHEN** użytkownik wysyła oczekujące QSO do Club Log
- **THEN** QSO ma nadal stan „do wysłania”, a raport podaje przyczynę z odpowiedzi

#### Scenario: Pierwsza wysyłka dużego logu
- **GIVEN** 1200 QSO do wysłania
- **WHEN** użytkownik wysyła oczekujące QSO do Club Log, a Club Log przyjmuje wszystkie
- **THEN** program wysyła 12 paczek, wszystkie 1200 QSO mają stan „wysłane”, a raport podaje 1200 przyjętych

### Requirement: Token testowy Club Log
Gdy Club Log sprawdzi QSO tokenem testowym i niczego nie zapisze, program MUST NOT zmieniać stanu tego QSO, a raport SHALL podać komunikat Club Log przy każdym takim QSO.

#### Scenario: Wysyłka tokenem testowym
- **GIVEN** token testowy i 2 QSO do wysłania
- **WHEN** Club Log odpowiada, że parametry są poprawne i nic nie zapisał
- **THEN** oba QSO mają nadal stan „do wysłania”, a raport podaje przy nich komunikat Club Log

### Requirement: Przerwana wysyłka do Club Log
Gdy Club Log odmówi dostępu z powodu tokenu albo znaku logu, program SHALL potraktować to jako odrzucone dane logowania serwisu i przerwać wysyłkę. Gdy Club Log odpowie innym błędem albo przekroczeniem limitu zapytań, program SHALL przerwać wysyłkę i pokazać błąd, przy limicie z czasem oczekiwania. W obu przypadkach QSO z paczek już przyjętych MUST zachować wynik, a pozostałe MUST NOT zmienić stanu.

#### Scenario: Odmowa w połowie wysyłki
- **GIVEN** 250 QSO do wysłania
- **WHEN** Club Log przyjmuje dwie pierwsze paczki, a przy trzeciej odmawia dostępu
- **THEN** 200 QSO ma stan „wysłane”, pozostałe 50 ma stan bez zmian, a program pokazuje, że dane logowania zostały odrzucone

#### Scenario: Limit zapytań
- **GIVEN** 150 QSO do wysłania
- **WHEN** Club Log przyjmuje pierwszą paczkę, a drugą odrzuca z powodu limitu zapytań z czasem oczekiwania 300 s
- **THEN** 100 QSO ma stan „wysłane”, 50 ma stan bez zmian, a program pokazuje błąd limitu z czasem oczekiwania 300 s

### Requirement: Zmiana znaku stacji w Profilu QSO
Gdy użytkownik zmieni znak stacji w Profilu QSO, program SHALL w tym samym zapisie oznaczyć jako „zmienione po wysłaniu” każde QSO tego profilu, które dziedziczy znak stacji z profilu i ma stan Club Log „wysłane”. Pozostałe QSO MUST NOT zmienić stanu Club Log. Zmiana innych pól stacji MUST NOT zmieniać stanu Club Log. Program SHALL dodać wpis INFO z liczbą oznaczonych QSO i nazwą profilu. Przy następnej wysyłce te QSO trafiają do logu nowego znaku.

#### Scenario: Nowy znak w profilu
- **GIVEN** profil „Dom” ze znakiem SP9ABC i trzema QSO: wysłanym do Club Log, wysłanym z własnym znakiem stacji SP9ABC/P i niewysłanym
- **WHEN** użytkownik zmienia znak w profilu „Dom” na SQ9ABC i potwierdza zmianę
- **THEN** pierwsze QSO ma stan Club Log „zmienione po wysłaniu”, pozostałe dwa mają stan bez zmian, a Dziennik ma wpis INFO `Club Log: 1 QSO(s) marked as modified after the station callsign changed in QSO Profile "Dom"`

#### Scenario: Zmiana lokatora w profilu
- **GIVEN** profil z QSO wysłanym do Club Log
- **WHEN** użytkownik zmienia w profilu tylko lokator stacji
- **THEN** QSO ma nadal stan Club Log „wysłane”, a Dziennik nie ma wpisu o oznaczeniu QSO

### Requirement: Zawartość wysyłki do Club Log
Wysyłany rekord SHALL zawierać znak korespondenta, datę i czas UTC, pasmo, częstotliwość, emisję, raporty RST, lokator korespondenta i potwierdzenia (karta QSL, LoTW), gdy są w QSO. Rekord MUST NOT zawierać imienia, QTH ani pól dodatkowych.

#### Scenario: QSO z imieniem
- **GIVEN** QSO z imieniem „Hans” i potwierdzeniem LoTW
- **WHEN** program wysyła je do Club Log
- **THEN** rekord ma `LOTW_QSL_RCVD` Y i nie ma pola `NAME`

### Requirement: Wpisy Club Log w Dzienniku
OxiLog SHALL dodawać wpis DEBUG przed każdą paczką z jej numerem, liczbą paczek i liczbą QSO, wpis DEBUG z całym zapytaniem paczki (metoda, adres, nagłówki i treść JSON, z tokenem zastąpionym znacznikiem), wpis DEBUG z kodem HTTP i liczbą wyników każdego rodzaju po każdej odpowiedzi oraz wpis WARN przy przekroczeniu limitu zapytań z czasem oczekiwania. Wpisy MUST NOT zawierać tokenu.

#### Scenario: Paczki w Dzienniku
- **GIVEN** uruchomienie z `--debug` i 150 QSO do wysłania
- **WHEN** Club Log przyjmuje obie paczki
- **THEN** Dziennik ma wpisy DEBUG `Club Log: batch 1/2, 100 QSO(s)` i `Club Log: batch 2/2, 50 QSO(s)`, wpisy DEBUG z zapytaniem każdej paczki, z nagłówkiem `Authorization: Bearer <hidden>` i treścią wysłaną do Club Log, wpisy DEBUG z kodem HTTP i wynikami każdej paczki, a żaden wpis nie zawiera tokenu

### Requirement: Zmiana profilu QSO wysłanego do Club Log
Gdy użytkownik wybierze w Edycji QSO inny Profil QSO, a efektywny znak stacji QSO ze stanem Club Log „wysłane” się przez to zmieni, program SHALL zapisać stan „zmienione po wysłaniu” i dodać wpis INFO jak przy zmianie pola łączności. Zmiana profilu bez zmiany znaku stacji MUST NOT zmieniać stanu Club Log. Stan Club Log ustawiony przez użytkownika w tej samej edycji MUST mieć pierwszeństwo. Stany LoTW i eQSL MUST pozostać bez zmian.

#### Scenario: Profil z innym znakiem
- **GIVEN** QSO z DL1ABC o 12:34 UTC 2026-12-01 ze stanem Club Log „wysłane”, w profilu ze znakiem SP9ABC
- **WHEN** użytkownik przenosi je do profilu ze znakiem SP9ABC/P
- **THEN** QSO ma stan Club Log „zmienione po wysłaniu”, a Dziennik ma wpis INFO `QSO with DL1ABC at 2026-12-01 12:34 UTC was changed after upload to Club Log`

#### Scenario: Profil z tym samym znakiem
- **GIVEN** QSO ze stanem Club Log „wysłane” w profilu ze znakiem SP9ABC
- **WHEN** użytkownik przenosi je do innego profilu ze znakiem SP9ABC
- **THEN** QSO ma nadal stan Club Log „wysłane”
