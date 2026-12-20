# Spec Delta

## ADDED Requirements

### Requirement: Lokatory ze sprawdzonej karty QSL
Edycja potwierdzenia kartą SHALL pozwalać operatorowi zapisać jeden lokator lub poprawną listę z granicy pól, gdy operator zweryfikował dane na karcie lub ustalił lokator z podanego na niej adresu. Cofnięcie statusu otrzymania karty MUST usunąć lokatory z karty i cofnąć kredyt CFD z tego źródła.

#### Scenario: Potwierdzenie papierowe z innym lokatorem niż w logu
- **GIVEN** w QSO zapisano JO90 i operator sprawdził na karcie lokator JO91
- **WHEN** operator zapisuje otrzymanie karty z lokatorem JO91
- **THEN** w VUCC potwierdzony jest JO91, a JO90 pozostaje wyłącznie lokatorem z logu

#### Scenario: Cofnięcie otrzymania karty
- **GIVEN** QSO z kartą i lokatorem z karty JO91
- **WHEN** operator odznacza otrzymanie karty i zapisuje
- **THEN** lokator z karty jest usunięty, a JO91 nie ma kredytu CFD z tego QSO

### Requirement: Ponowna weryfikacja lokatorów potwierdzeń
Zmiana znaku, czasu albo pasma QSO z zapisanymi lokatorami potwierdzeń MUST oznaczyć te lokatory do ponownej weryfikacji. Lokatory oznaczone do weryfikacji MUST NOT dawać kredytu CFD, dopóki operator nie potwierdzi ich w Edycji QSO albo nie zastąpi ich ponowny import LoTW.

#### Scenario: Zmiana pasma po imporcie LoTW
- **GIVEN** QSO na 2 m z lokatorem JO90 z LoTW
- **WHEN** operator zmienia pasmo QSO na 70 cm
- **THEN** JO90 nie ma kredytu CFD i QSO liczy się w QSO wymagających sprawdzenia
