# Spec Delta

## MODIFIED Requirements

### Requirement: Układ Standard okna New QSO
Okno New QSO w układzie Standard SHALL zawierać pola: znak korespondenta, częstotliwość, pasmo, emisja, RST nadany, RST odebrany, lokator korespondenta, referencje korespondenta (SOTA, POTA, WWFF, IOTA), rozwijaną sekcję propagacji i odbioru oraz rozwijaną sekcję danych stacji z wszystkimi polami Profilu QSO i mocą.

#### Scenario: Pola okna New QSO
- **GIVEN** otwarty log i aktywny Profil QSO
- **WHEN** użytkownik otwiera okno New QSO
- **THEN** okno pokazuje pola wpisu łączności, a w sekcji danych stacji wartości z aktywnego Profilu QSO i puste, edytowalne pole mocy

### Requirement: Pola zachowywane między łącznościami
Po zapisie QSO pola częstotliwości, pasma, emisji, propagacji, satelity oraz częstotliwości i pasma odbioru SHALL zachować wartości, a pola znaku, raportów RST, lokatora korespondenta, lokatorów granicznych korespondenta, referencji korespondenta i mocy MUST zostać wyczyszczone.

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

### Requirement: Moc w układzie Contest
Układ Contest nie ma pola mocy, więc QSO zapisane w tym układzie MUST NOT mieć mocy (`TX_PWR`), także wpisanej wcześniej w układzie Standard. Moc podana w grupie nadawanej MUST trafiać tylko do wymiany.

#### Scenario: Moc wpisana przed wejściem w zawody
- **GIVEN** moc 100 wpisana w New QSO w układzie Standard, bez zapisu QSO
- **WHEN** użytkownik przechodzi do układu Contest i zapisuje QSO
- **THEN** QSO nie ma mocy

#### Scenario: Moc w wymianie
- **GIVEN** aktywne zawody ARRL DX CW dla stacji z Polski
- **WHEN** operator zapisuje QSO z grupą nadawaną 100
- **THEN** QSO ma `STX_STRING` 100 i nie ma `TX_PWR`
