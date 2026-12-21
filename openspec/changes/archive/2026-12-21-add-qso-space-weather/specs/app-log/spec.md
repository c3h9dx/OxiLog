## MODIFIED Requirements

### Requirement: Aktualizacja danych w Dzienniku
Udane pobranie SHALL dodać wpis INFO o aktualizacji. Dla CTY i Big CTY wpis MUST podać liczbę krajów i zapis kopii lokalnej, a dla Big CTY także identyfikator wydania. Dla pogody kosmicznej wpis MUST podać nowe wartości indeksów K i A oraz SFI z czasami, których dotyczą. Nieudany zapis kopii lokalnej MUST dodać wpis WARN.

#### Scenario: Aktualizacja Big CTY
- **GIVEN** włączone pobieranie danych z internetu i kopia Big CTY starsza niż 7 dni
- **WHEN** program pobiera nowe wydanie Big CTY
- **THEN** Dziennik i konsola pokazują wpis INFO o próbie pobrania Big CTY, a potem wpis INFO z identyfikatorem wydania, liczbą krajów i zapisem kopii

#### Scenario: Nowe wartości pogody kosmicznej
- **WHEN** program pobiera indeksy K i A oraz SFI
- **THEN** Dziennik ma wpis INFO o próbie i wpis INFO z nowymi wartościami, np. `K 1 (2026-12-18T18:00:00Z), A 6 (2026-12-20), SFI 86 (2026-12-17T22:00:00Z)`

## ADDED Requirements

### Requirement: Ważność pogody kosmicznej w Dzienniku
Gdy wartość K, A albo SFI traci ważność bez nowszych danych, program SHALL dodać jeden wpis INFO z nazwą pola ADIF i czasem, którego wartość dotyczyła, np. `Space weather K_INDEX expired (period ended 2026-12-18T18:00:00Z)`. Przy zapisie QSO program MUST dodać wpis DEBUG z dopisanymi wartościami pod nazwami pól ADIF albo z nazwami pól pominiętych, bo były nieważne lub ich brakowało. Wpisy MUST NOT zawierać danych innych niż znak korespondenta, czas QSO i wartości pogody kosmicznej.

#### Scenario: Utrata ważności K
- **GIVEN** Kp za okres zakończony o 18:00 UTC i brak nowszych danych
- **WHEN** mija 21:30 UTC
- **THEN** Dziennik ma jeden wpis INFO o utracie ważności `K_INDEX`, także przy kolejnych sprawdzeniach

#### Scenario: Wartości dopisane do QSO
- **GIVEN** ważne K 2,33, A 6 i SFI 145
- **WHEN** operator zapisuje QSO z DL1ABC w New QSO
- **THEN** Dziennik ma wpis DEBUG `Space weather for QSO with DL1ABC 2026-12-21T13:05:00Z: SFI=145, K_INDEX=2, A_INDEX=6`

#### Scenario: Pominięta wartość
- **GIVEN** ważne A i SFI oraz nieważne K
- **WHEN** operator zapisuje QSO z DL1ABC
- **THEN** wpis DEBUG podaje dopisane `SFI` i `A_INDEX` oraz pominięte `K_INDEX`
