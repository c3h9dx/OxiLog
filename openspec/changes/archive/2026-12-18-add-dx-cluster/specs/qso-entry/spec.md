# Spec Delta

## MODIFIED Requirements

### Requirement: Układ Standard okna New QSO
Okno New QSO w układzie Standard SHALL zawierać pola: znak korespondenta, częstotliwość, pasmo, emisja, RST nadany, RST odebrany, lokator korespondenta, referencje korespondenta (SOTA, POTA, WWFF, IOTA) oraz rozwijaną sekcję danych stacji z wszystkimi polami Profilu QSO.

#### Scenario: Pola okna New QSO
- **GIVEN** otwarty log i aktywny Profil QSO
- **WHEN** użytkownik otwiera okno New QSO
- **THEN** okno pokazuje pola wpisu łączności, a w sekcji danych stacji wartości z aktywnego Profilu QSO jako podpowiedzi

### Requirement: Pola zachowywane między łącznościami
Po zapisie QSO pola częstotliwości, pasma i emisji SHALL zachować wartości, a pola znaku, raportów RST, lokatora korespondenta, referencji korespondenta i nadpisań danych stacji MUST zostać wyczyszczone.

#### Scenario: Kolejne QSO na tej samej częstotliwości
- **GIVEN** zapisane QSO na 14062 kHz w CW
- **WHEN** użytkownik wpisuje kolejny znak i zapisuje QSO
- **THEN** kolejne QSO ma częstotliwość 14062 kHz i emisję CW bez ponownego wpisywania

#### Scenario: Referencja nie przechodzi na kolejne QSO
- **GIVEN** zapisane QSO z referencją SOTA korespondenta OK/KR-001
- **WHEN** użytkownik wpisuje kolejny znak
- **THEN** pole referencji SOTA korespondenta jest puste
