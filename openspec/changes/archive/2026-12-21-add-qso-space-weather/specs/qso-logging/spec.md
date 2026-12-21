## ADDED Requirements

### Requirement: Pogoda kosmiczna w QSO
QSO SHALL móc zawierać SFI (liczba całkowita 0–300), indeks K (0–9) i indeks A (0–400), odpowiedniki pól ADIF `SFI`, `K_INDEX` i `A_INDEX`. Edycja QSO MUST zachować te wartości.

#### Scenario: Edycja innego pola
- **GIVEN** zapisane QSO z SFI 145, K 3 i A 6
- **WHEN** użytkownik zmienia w Edycji QSO imię korespondenta i zapisuje QSO
- **THEN** QSO nadal ma SFI 145, K 3 i A 6

### Requirement: Dopisywanie pogody kosmicznej przy zapisie
Przy zapisie w New QSO i z `LoggedADIF` program SHALL dopisać każdą z wartości SFI, K i A, która jest ważna w chwili QSO według wymagania „Ważność pogody kosmicznej”. Kp i SFI MUST być zaokrąglone do najbliższej liczby całkowitej. Wartość nieważna albo nieznana MUST zostać pusta. Wartość podana w rekordzie `LoggedADIF` MUST mieć pierwszeństwo.

#### Scenario: Zapis z ważnymi wartościami
- **GIVEN** ważne Kp 2,67, Ap 6 i SFI 145,4
- **WHEN** operator zapisuje QSO z DL1ABC w New QSO
- **THEN** QSO ma SFI 145, K 3 i A 6

#### Scenario: QSO z czasem z przeszłości
- **GIVEN** ważne tylko wartości z dzisiejszego dnia
- **WHEN** WSJT-X przesyła `LoggedADIF` z QSO sprzed trzech dni
- **THEN** QSO nie ma SFI, K ani A

#### Scenario: WSJT-X z własnym SFI
- **GIVEN** ważne K, A i SFI 145
- **WHEN** WSJT-X przesyła `LoggedADIF` z polem `SFI` 150
- **THEN** QSO ma SFI 150 z rekordu oraz K i A dopisane przez program
