# Spec Delta

## MODIFIED Requirements

### Requirement: Karta Emisje
Okno Ustawień SHALL mieć kartę „Emisje” z polem wyboru przy każdej emisji znanej programowi, w grupach CW, Fonia i Cyfrowe. Zaznaczone emisje MUST tworzyć listę emisji w New QSO w zawodach, których definicja nie podaje emisji, w tej samej kolejności co na karcie. Karta MUST NOT wpływać na filtr emisji Band Mapy. Domyślnie MUST być zaznaczone CW, SSB, AM, FM, FT8, FT4, RTTY, PSK31, JT65, Q65 i MSK144. Karta MUST działać bez otwartego logu.

#### Scenario: Pierwsze uruchomienie
- **GIVEN** plik ustawień bez listy emisji
- **WHEN** operator otwiera w Ustawieniach kartę Emisje
- **THEN** zaznaczone są emisje domyślne, a pozostałe, np. USB, LSB i JT9, są niezaznaczone

#### Scenario: Zaznaczenie emisji
- **GIVEN** aktywne zawody bez podanych emisji i niezaznaczona emisja JT9
- **WHEN** operator zaznacza JT9 na karcie Emisje
- **THEN** JT9 jest od razu na liście emisji w New QSO, także po ponownym uruchomieniu programu

#### Scenario: Karta bez otwartego logu
- **GIVEN** żaden log nie jest otwarty
- **WHEN** operator odznacza PSK31 na karcie Emisje
- **THEN** zmiana jest zapisana, a PSK31 nie ma na liście emisji

#### Scenario: Filtr Band Mapy bez zmian
- **GIVEN** filtr Band Mapy ustawiony na CW
- **WHEN** operator odznacza CW na karcie Emisje
- **THEN** filtr Band Mapy nadal pokazuje CW
