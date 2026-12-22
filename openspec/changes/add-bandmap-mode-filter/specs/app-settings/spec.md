# Spec Delta

## ADDED Requirements

### Requirement: Karta Emisje
Okno Ustawień SHALL mieć kartę „Emisje” z polem wyboru przy każdej emisji znanej programowi, w grupach CW, Fonia i Cyfrowe. Zaznaczone emisje MUST tworzyć jedną, wspólną dla całego programu listę emisji do wyboru, w tej samej kolejności co na karcie. Domyślnie MUST być zaznaczone CW, SSB, AM, FM, FT8, FT4, RTTY, PSK31, JT65, Q65 i MSK144. Karta MUST działać bez otwartego logu.

#### Scenario: Pierwsze uruchomienie
- **GIVEN** plik ustawień bez listy emisji
- **WHEN** operator otwiera w Ustawieniach kartę Emisje
- **THEN** zaznaczone są emisje domyślne, a pozostałe, np. USB, LSB i JT9, są niezaznaczone

#### Scenario: Zaznaczenie emisji
- **GIVEN** otwarte okno Band Map i niezaznaczona emisja JT9
- **WHEN** operator zaznacza JT9 na karcie Emisje
- **THEN** JT9 jest od razu na liście emisji Band Mapy, także po ponownym uruchomieniu programu

#### Scenario: Karta bez otwartego logu
- **GIVEN** żaden log nie jest otwarty
- **WHEN** operator odznacza PSK31 na karcie Emisje
- **THEN** zmiana jest zapisana, a PSK31 nie ma na liście emisji

### Requirement: Zasięg listy emisji
Lista z karty Emisje SHALL wyznaczać tylko to, co program proponuje do wyboru. Odznaczenie emisji MUST NOT zmieniać zapisanych QSO, ustalania emisji spotów, importu ani eksportu, ani blokować zapisu QSO w tej emisji.

#### Scenario: QSO w odznaczonej emisji
- **GIVEN** odznaczona emisja RTTY i log z QSO w RTTY
- **WHEN** operator wpisuje w New QSO emisję RTTY i zapisuje kolejne QSO
- **THEN** QSO jest zapisane w RTTY, a wcześniejsze QSO się nie zmieniają
