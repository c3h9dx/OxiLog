# Spec Delta

## Purpose

Określa współpracę OxiLog z Club Log: konto Club Log w Ustawieniach, wysyłkę QSO pojedynczo albo plikiem, odczyt odpowiedzi i ponowną wysyłkę QSO zmienionych po wysłaniu.

## ADDED Requirements

### Requirement: Konto Club Log
Karta Serwisy w Ustawieniach SHALL mieć sekcję Club Log z przełącznikiem, e-mailem, hasłem, znakiem logu i kluczem API. Hasło i klucz API są sekretami. Znak logu MUST być znakiem stacji konta. Gdy brakuje któregokolwiek pola, polecenia Club Log MUST być niedostępne, a sekcja SHALL wskazać brakujące pole.

#### Scenario: Brak klucza API
- **GIVEN** włączony Club Log z e-mailem, hasłem i znakiem, ale bez klucza API
- **WHEN** użytkownik otwiera menu Log → Serwisy
- **THEN** polecenie „Wyślij oczekujące do Club Log” jest niedostępne, a sekcja Club Log wskazuje brak klucza API

### Requirement: Wysyłka pojedynczych QSO
Gdy do wysłania jest najwyżej 50 QSO, program SHALL wysłać każde osobno i odczytać wynik każdego. Club Log przyjmujący QSO albo poprawiający istniejące daje „przyjęte”, duplikat daje „już obecne”, a odmowa z przyczyną daje „odrzucone”.

#### Scenario: Poprawione QSO
- **GIVEN** QSO ze stanem Club Log „zmienione po wysłaniu”
- **WHEN** użytkownik wysyła oczekujące QSO do Club Log, a Club Log odpowiada, że poprawił QSO
- **THEN** QSO ma stan Club Log „wysłane” z dzisiejszą datą

#### Scenario: Odrzucone QSO
- **GIVEN** QSO do wysłania, którego Club Log nie przyjmuje z przyczyną podaną w odpowiedzi
- **WHEN** użytkownik wysyła oczekujące QSO do Club Log
- **THEN** QSO ma nadal stan „do wysłania”, a raport podaje przyczynę z odpowiedzi

### Requirement: Wysyłka pliku
Gdy do wysłania jest więcej niż 50 QSO, program SHALL wysłać je jednym plikiem ADIF do przetworzenia przez Club Log, bez usuwania logu w Club Log. Gdy Club Log przyjmie plik, wszystkie wysłane QSO MUST dostać stan „wysłane”, a raport SHALL informować, że Club Log przetworzy je później i nie podał wyniku dla pojedynczych QSO.

#### Scenario: Pierwsza wysyłka dużego logu
- **GIVEN** 1200 QSO do wysłania ze znakiem stacji konta
- **WHEN** użytkownik wysyła oczekujące QSO do Club Log, a Club Log przyjmuje plik
- **THEN** wszystkie 1200 QSO ma stan „wysłane”, a raport informuje o przetwarzaniu przez Club Log

### Requirement: Odrzucone logowanie do Club Log
Gdy Club Log odmówi dostępu z powodu e-maila, hasła albo klucza API, program SHALL potraktować to jako odrzucone dane logowania serwisu, przerwać wysyłkę i MUST NOT zmieniać stanu QSO, które nie zostały już przyjęte.

#### Scenario: Odmowa w połowie wysyłki
- **GIVEN** 10 QSO do wysłania pojedynczo
- **WHEN** Club Log przyjmuje 3 QSO, a przy czwartym odmawia dostępu
- **THEN** 3 QSO mają stan „wysłane”, pozostałe 7 ma stan bez zmian, a program pokazuje, że dane logowania zostały odrzucone

### Requirement: Zawartość wysyłki do Club Log
Wysyłany rekord SHALL zawierać znak korespondenta, datę i czas UTC, pasmo, częstotliwość, emisję, raporty RST, lokator korespondenta i potwierdzenia (karta QSL, LoTW), gdy są w QSO. Rekord MUST NOT zawierać imienia, QTH ani pól dodatkowych.

#### Scenario: QSO z imieniem
- **GIVEN** QSO z imieniem „Hans” i potwierdzeniem LoTW
- **WHEN** program wysyła je do Club Log
- **THEN** rekord ma `LOTW_QSL_RCVD` Y i nie ma pola `NAME`

### Requirement: Wpisy Club Log w Dzienniku
OxiLog SHALL dodawać wpis DEBUG z wybranym sposobem wysyłki (pojedynczo albo plik) i liczbą QSO oraz wpis INFO po przyjęciu pliku, że Club Log przetworzy go później. Wpisy MUST NOT zawierać hasła ani klucza API.

#### Scenario: Wysyłka pliku w Dzienniku
- **WHEN** Club Log przyjmuje plik z 1200 QSO
- **THEN** Dziennik ma wpis INFO, że Club Log przyjął 1200 QSO do przetworzenia, bez klucza API
