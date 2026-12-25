# Spec Delta

## MODIFIED Requirements

### Requirement: Zapis QSO
Program SHALL zapisywać QSO zawierające co najmniej znak korespondenta, datę i czas w UTC, pasmo lub częstotliwość, emisję oraz raporty RST nadany i odebrany. Znak korespondenta, data i czas, pasmo lub częstotliwość oraz emisja MUST być wypełnione. Nowe QSO SHALL dostać czas podany przez operatora, a bez niego czas UTC chwili zapisu.

#### Scenario: Zapis kompletnego QSO
- **WHEN** użytkownik bez podawania czasu wpisuje znak DL1ABC, częstotliwość 14.025 MHz, emisję CW, RST 599/579 i zapisuje QSO
- **THEN** program zapisuje QSO z tymi danymi i czasem UTC chwili zapisu

#### Scenario: Brak znaku korespondenta
- **WHEN** użytkownik próbuje zapisać QSO bez znaku korespondenta
- **THEN** program odmawia zapisu i wskazuje brakujące pole

### Requirement: Pogoda kosmiczna w QSO
QSO SHALL móc zawierać SFI (liczba całkowita 0–300), indeks K (0–9) i indeks A (0–400), odpowiedniki pól ADIF `SFI`, `K_INDEX` i `A_INDEX`. Edycja QSO bez zmiany czasu MUST zachować te wartości.

#### Scenario: Edycja innego pola
- **GIVEN** zapisane QSO z SFI 145, K 3 i A 6
- **WHEN** użytkownik zmienia w Edycji QSO imię korespondenta i zapisuje QSO
- **THEN** QSO nadal ma SFI 145, K 3 i A 6

## ADDED Requirements

### Requirement: Pogoda kosmiczna po zmianie czasu QSO
Po zmianie czasu w Edycji QSO program SHALL dla każdej z wartości SFI, K i A osobno zapisać wartość ważną w nowym czasie. Gdy takiej nie ma, a czas zmienił się w dowolną stronę o więcej niż okres odświeżania tej wartości (K: 3 h, A i SFI: 24 h), program MUST ją usunąć z QSO. Przy mniejszej albo równej zmianie MUST zostawić dotychczasową.

#### Scenario: Ważne wartości dla nowego czasu
- **GIVEN** QSO z SFI 100, K 1 i A 2 oraz SFI 145, K 3 i A 6 ważne w nowym czasie
- **WHEN** użytkownik zmienia czas QSO w Edycji QSO i zapisuje
- **THEN** QSO ma SFI 145, K 3 i A 6

#### Scenario: Mała poprawka starego QSO
- **GIVEN** QSO sprzed miesiąca z SFI 100, K 1 i A 2, bez ważnych wartości dla jego czasu
- **WHEN** użytkownik przesuwa czas QSO o 3 godziny
- **THEN** QSO nadal ma SFI 100, K 1 i A 2

#### Scenario: Zmiana większa niż okres K
- **GIVEN** to samo QSO
- **WHEN** użytkownik przesuwa czas QSO wstecz o 5 godzin
- **THEN** QSO ma SFI 100 i A 2, a nie ma K

#### Scenario: Zmiana większa niż doba
- **GIVEN** to samo QSO
- **WHEN** użytkownik przesuwa czas QSO o dwa dni
- **THEN** QSO nie ma SFI, K ani A

### Requirement: Wpis o zmianie pogody kosmicznej w Dzienniku
Gdy zmiana czasu w Edycji QSO zmieniła SFI, K albo A, program SHALL dodać wpis INFO ze znakiem, nowym czasem oraz starą i nową wartością zmienionych pól pod nazwami ADIF, np. `Space weather of QSO with DL1ABC updated for new time 2026-11-20T18:45:00Z: SFI 100 -> 145, K_INDEX 1 -> none`. Bez zmiany wartości wpis MUST NOT powstać.

#### Scenario: Usunięte K w Dzienniku
- **GIVEN** QSO z DL1ABC z SFI 100, K 1 i A 2, bez ważnych wartości dla jego czasu
- **WHEN** użytkownik przesuwa czas QSO na 2026-11-20 18:45 UTC, o 5 godzin
- **THEN** Dziennik ma wpis INFO `Space weather of QSO with DL1ABC updated for new time 2026-11-20T18:45:00Z: K_INDEX 1 -> none`

#### Scenario: Zachowane wartości w Dzienniku
- **WHEN** użytkownik przesuwa czas starego QSO o godzinę, a SFI, K i A zostają
- **THEN** Dziennik nie ma wpisu o zmianie pogody kosmicznej

### Requirement: Pogoda kosmiczna przy ręcznym czasie
Przy zapisie z ręcznym czasem program SHALL dopisać tylko te wartości SFI, K i A, które są ważne w podanym czasie według wymagania „Ważność pogody kosmicznej”. Pozostałe MUST być puste.

#### Scenario: QSO sprzed kilku dni
- **GIVEN** ważne SFI, K i A tylko z dzisiejszego dnia
- **WHEN** operator zapisuje w New QSO łączność z ręcznym czasem sprzed trzech dni
- **THEN** QSO nie ma SFI, K ani A

#### Scenario: Część wartości ważna
- **GIVEN** czas, w którym znane A i SFI są ważne, a znane K nie
- **WHEN** operator zapisuje QSO z tym czasem
- **THEN** QSO ma A i SFI, a nie ma K

### Requirement: Wpis o ręcznym czasie w Dzienniku
Udany zapis nowego QSO z ręcznym czasem SHALL dodać wpis INFO `QSO with DL1ABC saved with manual time 2026-12-20T18:45:00Z`, ze znakiem i czasem tego QSO. Zapis odrzucony z powodu czasu MUST dodać wpis ERROR z przyczyną.

#### Scenario: Zapis z ręcznym czasem w Dzienniku
- **WHEN** operator zapisuje QSO z DL1ABC z ręcznym czasem 2026-12-20 18:45
- **THEN** Dziennik ma wpis INFO `QSO with DL1ABC saved with manual time 2026-12-20T18:45:00Z`

#### Scenario: Zapis z czasem bieżącym w Dzienniku
- **WHEN** operator zapisuje QSO przy włączonym „Czas teraz”
- **THEN** Dziennik nie ma wpisu o ręcznym czasie

#### Scenario: Odrzucony czas w Dzienniku
- **WHEN** operator próbuje zapisać QSO z czasem z przyszłości
- **THEN** Dziennik ma wpis ERROR z przyczyną
