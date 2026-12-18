# Spec Delta

## MODIFIED Requirements

### Requirement: Okno Mapa
Program SHALL udostępniać okno Mapa, które MUST dać się otworzyć i zamknąć z menu Okno i które MUST działać w trybie jednookienkowym i wielookienkowym tak jak pozostałe okna, z zapamiętaniem miejsca w układzie ramek albo położenia i rozmiaru okna.

#### Scenario: Otwarcie okna Mapa
- **GIVEN** otwarty log
- **WHEN** użytkownik wybiera Mapa z menu Okno
- **THEN** program pokazuje okno Mapa, a po ponownym uruchomieniu okno jest otwarte w tym samym miejscu

### Requirement: Kierunek i odległość do korespondenta
Gdy znane są pozycje własnej stacji i korespondenta, okno Mapa SHALL łączyć je linią oraz pokazywać tekstem azymut (w stopniach, od północy, krótką drogą) i odległość po kole wielkim (w kilometrach).

#### Scenario: Azymut i odległość
- **GIVEN** własna stacja w lokatorze JO90 i korespondent w lokatorze JO62
- **WHEN** okno Mapa pokazuje obie pozycje
- **THEN** okno pokazuje azymut około 300° i odległość około 471 km (środki pól: 19° E 50,5° N i 13° E 52,5° N)
