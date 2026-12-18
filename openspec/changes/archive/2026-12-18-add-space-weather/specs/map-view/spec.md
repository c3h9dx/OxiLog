# Spec Delta

## ADDED Requirements

### Requirement: Indeks K i SFI
Okno Mapa SHALL pokazywać na mapie, w prawym dolnym rogu (po przeciwnej stronie niż napis z azymutem), krótki napis z ostatnim planetarnym indeksem K (Kp) i strumieniem słonecznym 10,7 cm (SFI), bez czasu pomiaru. Wartości MUST pochodzić z danych pobranych z internetu albo z ich lokalnej kopii. Gdy indeks K jest starszy niż 12 godzin albo SFI (mierzony raz dziennie) starszy niż 48 godzin, napis MUST oznaczać wartości jako nieaktualne.

#### Scenario: Aktualne wartości
- **GIVEN** pobrane dane: Kp 3 o 12:00 UTC i SFI 145 z dzisiejszego pomiaru, mapa 600 × 300 px
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** w prawym dolnym rogu mapy widać „K 3 · SFI 145” bez czasu pomiaru

#### Scenario: Stare dane
- **GIVEN** lokalna kopia z pomiarem sprzed 2 dni i brak sieci
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** napis pokazuje wartości z kopii z oznaczeniem, że są nieaktualne

#### Scenario: Brak danych
- **GIVEN** pierwsze uruchomienie programu bez sieci, brak lokalnej kopii
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** na mapie nie ma napisu z indeksem K i SFI, a mapa działa normalnie

### Requirement: Odświeżanie indeksu K i SFI
Program SHALL odświeżać indeks K i SFI co 3 godziny według zasad pobierania danych w tle. Okno Mapa MUST pokazać nowe wartości od razu po pobraniu, bez ponownego otwierania okna.

#### Scenario: Nowe wartości przy otwartej Mapie
- **GIVEN** otwarte okno Mapa z wartością K 2
- **WHEN** program pobiera nowe dane z wartością K 4
- **THEN** okno Mapa pokazuje K 4 bez działania użytkownika
