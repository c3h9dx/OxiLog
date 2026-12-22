# Spec Delta

## MODIFIED Requirements

### Requirement: Układ Standard okna New QSO
Okno New QSO w układzie Standard SHALL zawierać pola: znak korespondenta, częstotliwość, pasmo, emisja, RST nadany, RST odebrany, lokator korespondenta, referencje korespondenta (SOTA, POTA, WWFF, IOTA), rozwijaną sekcję propagacji i odbioru oraz rozwijaną sekcję danych stacji z wszystkimi polami Profilu QSO.

#### Scenario: Pola okna New QSO
- **GIVEN** otwarty log i aktywny Profil QSO
- **WHEN** użytkownik otwiera okno New QSO
- **THEN** okno pokazuje pola wpisu łączności, a w sekcji danych stacji wartości z aktywnego Profilu QSO jako podpowiedzi

### Requirement: Pola zachowywane między łącznościami
Po zapisie QSO pola częstotliwości, pasma, emisji, propagacji, satelity oraz częstotliwości i pasma odbioru SHALL zachować wartości, a pola znaku, raportów RST, lokatora korespondenta, lokatorów granicznych korespondenta, referencji korespondenta i nadpisań danych stacji MUST zostać wyczyszczone.

#### Scenario: Kolejne QSO na tej samej częstotliwości
- **GIVEN** zapisane QSO na 14062 kHz w CW
- **WHEN** użytkownik wpisuje kolejny znak i zapisuje QSO
- **THEN** kolejne QSO ma częstotliwość 14062 kHz i emisję CW bez ponownego wpisywania

#### Scenario: Referencja nie przechodzi na kolejne QSO
- **GIVEN** zapisane QSO z referencją SOTA korespondenta OK/KR-001
- **WHEN** użytkownik wpisuje kolejny znak
- **THEN** pole referencji SOTA korespondenta jest puste

#### Scenario: Kolejne QSO przez tego samego satelitę
- **GIVEN** zapisane w New QSO QSO z propagacją SAT, satelitą RS-44, częstotliwością odbioru 435640 kHz, pasmem odbioru 70CM i lokatorami granicznymi korespondenta JO90,JO91
- **WHEN** użytkownik wpisuje kolejny znak i zapisuje QSO
- **THEN** kolejne QSO ma propagację SAT, satelitę RS-44, częstotliwość odbioru 435640 kHz i pasmo odbioru 70CM, a nie ma lokatorów granicznych korespondenta

## ADDED Requirements

### Requirement: Sekcja propagacji i odbioru w New QSO
W układzie Standard New QSO SHALL mieć rozwijaną sekcję z polami: propagacja, satelita, częstotliwość odbioru, pasmo odbioru i lokatory graniczne korespondenta. Propagację MUST dać się wybrać z listy kodów ADIF z opisem albo wpisać jako kod z klawiatury. Pola MUST być dostępne Tabem, a Enter w każdym z nich MUST zapisywać QSO. Wszystkie MAY pozostać puste.

#### Scenario: Zapis łączności satelitarnej
- **GIVEN** aktywny Profil QSO i układ Standard
- **WHEN** użytkownik wpisuje znak DL1ABC, częstotliwość 145950, rozwija sekcję, wpisuje propagację `sat`, satelitę RS-44 i częstotliwość odbioru 435640, po czym naciska Enter
- **THEN** QSO ma propagację SAT, satelitę RS-44, częstotliwość odbioru 435640 kHz i pasmo odbioru 70CM

#### Scenario: Nieznany kod propagacji
- **WHEN** użytkownik wpisuje propagację XYZ i próbuje zapisać QSO
- **THEN** program odmawia zapisu, zachowuje wpisane wartości i wskazuje pole propagacji na pasku stanu i we wpisie ERROR w Dzienniku

### Requirement: Podsumowanie zwiniętej sekcji propagacji i odbioru
Gdy w sekcji propagacji i odbioru jest niepusta wartość, nagłówek zwiniętej sekcji SHALL ją pokazywać. Stan zwinięcia MUST NOT wpływać na zapisywane wartości i MUST pozostać bez zmian po zapisie QSO.

#### Scenario: Zachowana propagacja przy zwiniętej sekcji
- **GIVEN** po zapisie QSO zostały propagacja SAT, satelita RS-44 i pasmo odbioru 70CM
- **WHEN** użytkownik zwija sekcję
- **THEN** nagłówek sekcji pokazuje SAT, RS-44 i 70CM

### Requirement: Pasmo odbioru z częstotliwości odbioru
Gdy użytkownik wpisze w New QSO częstotliwość odbioru leżącą w jednym z pasm krótkofalarskich, program SHALL ustawić pasmo odbioru na to pasmo. Częstotliwość odbioru poza pasmami MUST zostawić pasmo odbioru bez zmian. Wpis MUST NOT zmieniać częstotliwości ani pasma nadawania.

#### Scenario: Wpis częstotliwości odbioru
- **GIVEN** częstotliwość 145950 kHz, pasmo 2M i puste pasmo odbioru
- **WHEN** użytkownik wpisuje częstotliwość odbioru 435640 kHz
- **THEN** pasmo odbioru pokazuje 70CM, a pasmo nadawania 2M

### Requirement: Propagacja i odbiór po wybraniu spotu
Przeniesienie spotu do New QSO SHALL wyczyścić propagację, satelitę, częstotliwość odbioru, pasmo odbioru i lokatory graniczne korespondenta.

#### Scenario: Spot po pracy przez satelitę
- **GIVEN** w New QSO zostały propagacja SAT, satelita RS-44 i pasmo odbioru 70CM
- **WHEN** użytkownik przenosi do New QSO spot JA1ABC na 14025 kHz i zapisuje QSO
- **THEN** QSO nie ma propagacji, satelity ani danych odbioru

### Requirement: Propagacja i odbiór poza układem Contest
Układ Contest MUST NOT pokazywać sekcji propagacji i odbioru. QSO zapisane w układzie Contest MUST NOT dostać wartości, które zostały w tej sekcji w układzie Standard.

#### Scenario: Zawody po pracy przez satelitę
- **GIVEN** w układzie Standard zostały propagacja SAT i satelita RS-44
- **WHEN** użytkownik przełącza okno na układ Contest i zapisuje QSO
- **THEN** QSO nie ma propagacji ani satelity
