# Zmiany specyfikacji

## ADDED Requirements

### Requirement: Okno problematycznych wpisów
Gdy import ma problematyczne wpisy, czyli takie, których dane nie trafiły do logu, podsumowanie SHALL mieć przycisk „Pokaż problematyczne (N)” z ich liczbą. Przycisk otwiera okno z tymi wpisami w polu tekstowym, w którym można zaznaczać tekst, ale MUST NOT dać się go zmienić. Bez problematycznych wpisów przycisku MUST NOT być. Zamknięcie okna, także klawiszem Esc, wraca do podsumowania.

#### Scenario: Otwarcie okna
- **GIVEN** podsumowanie importu z 2 rekordami odrzuconymi i 48 duplikatami
- **WHEN** użytkownik naciska „Pokaż problematyczne (50)”
- **THEN** otwiera się okno z 50 wpisami

#### Scenario: Import bez problemów
- **WHEN** wszystkie rekordy pliku trafiają do logu, a jeden ma pole zachowane jako dodatkowe
- **THEN** podsumowanie nie ma przycisku „Pokaż problematyczne”

#### Scenario: Powrót do podsumowania
- **GIVEN** otwarte okno problematycznych wpisów
- **WHEN** użytkownik naciska Esc
- **THEN** zamyka się tylko to okno, a podsumowanie jest nadal widoczne

#### Scenario: Próba zmiany tekstu
- **GIVEN** kursor w polu tekstowym okna
- **WHEN** użytkownik pisze, wkleja albo naciska Delete
- **THEN** tekst się nie zmienia

### Requirement: Tekst problematycznych wpisów
Tekst problematycznych wpisów SHALL być poprawnym plikiem ADIF z nagłówkiem. Każdy rekord MUST mieć wszystkie odczytane pola z pierwotnymi wartościami, a bezpośrednio przed nim MUST być komentarz w języku interfejsu z przyczyną problemu. Komentarz MUST NOT zawierać znaku `<`, także z danych rekordu.

#### Scenario: Rekord odrzucony
- **WHEN** rekord 17 pliku z DL1ABC na 20M nie ma emisji
- **THEN** przed rekordem jest komentarz z numerem 17 i przyczyną „brak emisji”, a rekord ma `<CALL:6>DL1ABC` i `<BAND:3>20M`

#### Scenario: Ponowny odczyt
- **GIVEN** zapisany tekst z 3 problematycznymi wpisami
- **WHEN** program odczytuje go jako plik ADIF
- **THEN** odczytuje 3 rekordy z tymi samymi polami i wartościami co w pliku źródłowym, bez tekstu komentarzy

#### Scenario: Znak specjalny w danych
- **GIVEN** odrzucony rekord, którego znak ma wartość `<EOR>`
- **WHEN** program tworzy tekst
- **THEN** komentarz nie zawiera `<`, a ponowny odczyt daje tę samą liczbę rekordów

### Requirement: Kopiowanie i zapis problematycznych wpisów
Okno SHALL mieć przyciski „Kopiuj” i „Zapisz .adi…”, które MUST obejmować wszystkie problematyczne wpisy. Wynik zapisu MUST trafić na pasek stanu i do Dziennika: udany jako INFO z liczbą wpisów i ścieżką, a nieudany jako ERROR ze ścieżką i przyczyną. Błąd MUST być widoczny także w oknie, a komunikat o udanym kopiowaniu albo zapisie MUST NOT się w nim pojawiać. Rezygnacja z wyboru pliku MUST NOT dodawać wpisu.

#### Scenario: Zapis do pliku
- **GIVEN** okno z 50 problematycznymi wpisami
- **WHEN** użytkownik zapisuje je do pliku
- **THEN** plik ma 50 rekordów z komentarzami, okno nie pokazuje potwierdzenia, a pasek stanu i Dziennik mają wpis INFO z liczbą 50 i ścieżką

#### Scenario: Nieudany zapis
- **WHEN** wybranego pliku nie można zapisać
- **THEN** okno pokazuje błąd i pozostaje otwarte, a Dziennik ma wpis ERROR ze ścieżką i przyczyną

#### Scenario: Kopiowanie
- **WHEN** użytkownik naciska „Kopiuj” w oknie z 1200 wpisami
- **THEN** schowek zawiera wszystkie 1200 wpisów z komentarzami

## MODIFIED Requirements

### Requirement: Raport importu
Po imporcie program SHALL pokazać raport: liczbę zaimportowanych QSO, duplikatów i rekordów odrzuconych oraz nazwy pól zachowanych jako dodatkowe z liczbą wystąpień. Pojedynczych duplikatów i rekordów odrzuconych raport MUST NOT wymieniać: są problematycznymi wpisami. Import MUST być wykonany w całości albo wcale: błąd zapisu w trakcie MUST zostawić log bez QSO z tego importu.

#### Scenario: Pola dodatkowe w raporcie
- **GIVEN** plik, którego rekordy mają pola `NOTES` i `QSL_VIA`
- **WHEN** użytkownik importuje plik
- **THEN** raport wymienia `NOTES` i `QSL_VIA` jako pola zachowane w QSO

#### Scenario: Liczby bez listy wpisów
- **WHEN** import odrzuca 2 rekordy i pomija 48 duplikatów
- **THEN** raport podaje 2 odrzucone i 48 duplikatów, bez znaków i numerów tych rekordów

### Requirement: Lista pominiętych duplikatów
Problematyczne wpisy importu ADIF SHALL obejmować rekordy odrzucone, a po nich pominięte duplikaty, w każdej grupie w kolejności z pliku. Komentarz duplikatu MUST podawać numer rekordu, znak, pasmo, emisję i czas UTC z pliku oraz czas QSO z logu albo numer wcześniejszego rekordu pliku, z którym rekord się powtarza. Pole tekstowe okna MAY pokazać tylko pierwsze 500 wpisów i MUST wtedy podać liczbę pozostałych.

#### Scenario: Duplikat QSO z logu
- **GIVEN** log z QSO z DL1ABC na 20M w CW 2026-12-20 18:30:42
- **WHEN** użytkownik importuje plik, którego rekord 2 to ta sama łączność z `TIME_ON` 1830
- **THEN** komentarz podaje rekord 2 z DL1ABC, 20M, CW i czasem z pliku oraz QSO z logu z czasem 2026-12-20 18:30:42, a rekord ma nadal `TIME_ON` 1830

#### Scenario: Duplikat w pliku
- **GIVEN** plik, którego rekord 3 powtarza rekord 1
- **WHEN** użytkownik importuje plik do pustego logu
- **THEN** komentarz podaje rekord 3 jako powtórzenie rekordu 1

#### Scenario: Duża liczba duplikatów
- **GIVEN** log z zaimportowanym plikiem z 1200 QSO
- **WHEN** użytkownik importuje ten plik ponownie i otwiera problematyczne wpisy
- **THEN** raport podaje 1200 duplikatów, a pole pokazuje pierwsze 500 wpisów i informację o 700 kolejnych

#### Scenario: Odrzucony rekord za duplikatami
- **GIVEN** plik, którego rekordy 1–600 są duplikatami, a rekord 601 nie ma emisji
- **WHEN** użytkownik importuje plik i otwiera problematyczne wpisy
- **THEN** pierwszym wpisem jest rekord 601
