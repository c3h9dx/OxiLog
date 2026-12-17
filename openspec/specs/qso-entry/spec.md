# qso-entry Specification

## Purpose

Określa okno New QSO w układzie Standard: pola wpisu łączności, pracę z klawiatury i dane stacji pochodzące z aktywnego Profilu QSO.

## Requirements

### Requirement: Układ Standard okna New QSO
Okno New QSO w układzie Standard SHALL zawierać pola: znak korespondenta, częstotliwość, pasmo, emisja, RST nadany, RST odebrany, lokator korespondenta oraz rozwijaną sekcję danych stacji z wszystkimi polami Profilu QSO.

#### Scenario: Pola okna New QSO
- **GIVEN** otwarty log i aktywny Profil QSO
- **WHEN** użytkownik otwiera okno New QSO
- **THEN** okno pokazuje pola wpisu łączności, a w sekcji danych stacji wartości z aktywnego Profilu QSO jako podpowiedzi

### Requirement: Wpis QSO z klawiatury
Użytkownik SHALL móc wpisać i zapisać QSO wyłącznie klawiaturą: Tab przechodzi między polami, Enter zapisuje QSO, Esc czyści pola łączności. Po zapisie kursor MUST wrócić do pola znaku korespondenta.

#### Scenario: Zapis Enterem
- **GIVEN** aktywny Profil QSO i kursor w polu znaku
- **WHEN** użytkownik wpisuje znak, przechodzi Tabem do kolejnych pól, wpisuje częstotliwość i naciska Enter
- **THEN** program zapisuje QSO, czyści znak i raporty, a kursor jest w polu znaku

### Requirement: Pola zachowywane między łącznościami
Po zapisie QSO pola częstotliwości, pasma i emisji SHALL zachować wartości, a pola znaku, raportów RST, lokatora korespondenta i nadpisań danych stacji MUST zostać wyczyszczone.

#### Scenario: Kolejne QSO na tej samej częstotliwości
- **GIVEN** zapisane QSO na 14062 kHz w CW
- **WHEN** użytkownik wpisuje kolejny znak i zapisuje QSO
- **THEN** kolejne QSO ma częstotliwość 14062 kHz i emisję CW bez ponownego wpisywania

### Requirement: Brak aktywnego Profilu QSO
Gdy nie ma aktywnego Profilu QSO, okno New QSO SHALL informować o tym i wskazywać, gdzie wybrać profil. Zapis QSO MUST być wtedy odrzucony.

#### Scenario: Próba zapisu bez profilu
- **GIVEN** brak aktywnego Profilu QSO
- **WHEN** użytkownik próbuje zapisać QSO
- **THEN** program odmawia zapisu i wskazuje kartę Profile QSO w Ustawieniach

### Requirement: Szybki wybór aktywnego Profilu QSO
Okno New QSO SHALL pozwalać wybrać aktywny Profil QSO z listy profili logu bez otwierania Ustawień.

#### Scenario: Zmiana profilu na SOTA
- **GIVEN** log z profilami „Domyślny” i „SOTA SP/BZ-001”
- **WHEN** użytkownik wybiera w New QSO profil „SOTA SP/BZ-001”
- **THEN** kolejne zapisane QSO są powiązane z profilem SOTA, a podpowiedzi danych stacji pokazują jego wartości
