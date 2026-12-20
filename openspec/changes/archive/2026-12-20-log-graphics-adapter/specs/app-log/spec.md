## ADDED Requirements

### Requirement: Karta graficzna w Dzienniku
Po otwarciu okna głównego OxiLog SHALL dodać do Dziennika jeden wpis INFO z interfejsem grafiki, którym rysuje okna, i z nazwą karty graficznej, tak jak podaje je biblioteka rysująca. Wpis MUST powstać raz na uruchomienie programu, także bez otwartego logu, i MUST być widoczny na konsoli. Gdy biblioteka nie poda tych informacji, program SHALL działać dalej bez wpisu. Program MUST NOT zmieniać sposobu rysowania na podstawie tych informacji.

#### Scenario: Karta sprzętowa
- **WHEN** operator uruchamia OxiLog na komputerze z kartą graficzną i program rysuje przez DirectX 12
- **THEN** Dziennik zawiera wpis INFO z interfejsem `Dx12` i nazwą karty, np. `NVIDIA GeForce RTX 3060`

#### Scenario: Rysowanie programowe przez WARP
- **WHEN** operator uruchamia OxiLog w sesji pulpitu zdalnego bez sprzętowej karty graficznej
- **THEN** Dziennik zawiera wpis INFO z interfejsem `Dx12` i nazwą karty `Microsoft Basic Render Driver`
- **AND** program rysuje okna tak samo jak bez tego wpisu

#### Scenario: Rysowanie na procesorze
- **WHEN** operator uruchamia OxiLog ze zmienną `ICED_BACKEND=tiny-skia`
- **THEN** Dziennik zawiera wpis INFO z interfejsem `tiny-skia` i kartą `CPU`

#### Scenario: Jeden wpis na uruchomienie
- **WHEN** operator otwiera i zamyka kolejne okna systemowe albo otwiera inny log
- **THEN** Dziennik nadal zawiera dokładnie jeden wpis o karcie graficznej z bieżącego uruchomienia

#### Scenario: Brak informacji o karcie
- **WHEN** biblioteka rysująca nie poda informacji o karcie
- **THEN** program działa dalej, a Dziennik nie zawiera wpisu o karcie graficznej
