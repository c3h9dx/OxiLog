## MODIFIED Requirements

### Requirement: Emisja z radia
Program SHALL zamieniać emisję odczytaną z radia na emisję w logu: USB na USB, LSB na LSB, ogólne SSB na SSB, CW i CWR na CW, RTTY i RTTYR na RTTY, AM na AM, FM i WFM na FM. Dla emisji cyfrowych radia (PKTUSB, PKTLSB, PKTFM i podobnych) program MUST NOT zmieniać pola emisji, bo właściwą emisję (np. FT8) zna tylko program cyfrowy.

#### Scenario: Przejście na SSB
- **GIVEN** radio w CW, połączone z programem
- **WHEN** operator przełącza radio na USB
- **THEN** pole emisji w New QSO pokazuje USB

#### Scenario: Tryb cyfrowy
- **GIVEN** pole emisji ustawione ręcznie na FT8
- **WHEN** operator przełącza radio na PKTUSB
- **THEN** pole emisji nadal pokazuje FT8

#### Scenario: Radio zgłasza SSB bez określenia wstęgi
- **WHEN** radio przechodzi z LSB na ogólne SSB na tej samej częstotliwości
- **THEN** formularz pokazuje SSB i zapis QSO zachowuje SSB

### Requirement: Przestrajanie radia z programu
Program SHALL umożliwiać innym oknom ustawienie częstotliwości radia i, gdy jest znana, emisji. Dla USB i LSB polecenie MUST ustawić wskazaną wstęgę niezależnie od częstotliwości. Przy ogólnym SSB polecenie strojenia zachowuje dotychczasowy wybór według pasma. Gdy radio nie jest połączone, polecenie MUST zmieniać tylko pola New QSO.

#### Scenario: Przestrojenie przy braku połączenia
- **GIVEN** włączone sterowanie radiem i brak połączenia
- **WHEN** inne okno prosi o ustawienie częstotliwości 21 074 kHz
- **THEN** pole częstotliwości w New QSO pokazuje 21 074 kHz, a program nie zgłasza błędu

#### Scenario: Jawna wstęga przy strojeniu
- **WHEN** program otrzymuje polecenie przestrojenia połączonego radia na 7,1 MHz z emisją USB
- **THEN** ustawia USB
