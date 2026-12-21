# rig-control Specification

## Purpose

Określa sterowanie radiem (CAT) przez Hamlib `rigctld`: odczyt częstotliwości i emisji, ich wpływ na okno New QSO, przestrajanie radia z programu i stan połączenia.

## Requirements

### Requirement: Połączenie z radiem przez rigctld
Gdy sterowanie radiem jest włączone, program SHALL łączyć się po TCP z `rigctld` pod adresem i portem z karty Radio (domyślnie `localhost`, port 4532) i odczytywać częstotliwość oraz emisję w ustawionym odstępie (domyślnie 500 ms, od 250 do 2000 ms). Program MUST NOT uruchamiać `rigctld` sam.

#### Scenario: Połączenie przy starcie
- **GIVEN** włączone sterowanie radiem i działający `rigctld` na porcie 4532
- **WHEN** użytkownik uruchamia program
- **THEN** program łączy się z `rigctld` i odczytuje częstotliwość i emisję radia

### Requirement: Ponowne łączenie
Po utracie połączenia albo gdy `rigctld` nie odpowiada, program SHALL ponawiać łączenie co kilka sekund (co najwyżej co 10 s) bez komunikatów w oknach. Po odzyskaniu połączenia odczyt MUST wznowić się sam.

#### Scenario: Restart rigctld
- **GIVEN** program połączony z `rigctld`
- **WHEN** użytkownik zatrzymuje `rigctld` i po chwili uruchamia go ponownie
- **THEN** program pokazuje brak połączenia, a najpóźniej 10 s po ponownym uruchomieniu `rigctld` znów odczytuje radio

### Requirement: Stan połączenia w pasku stanu
Gdy sterowanie radiem jest włączone, pasek stanu okna głównego SHALL pokazywać stan połączenia z radiem: połączone (z częstotliwością) albo brak połączenia. Gdy sterowanie jest wyłączone, pasek stanu MUST NOT pokazywać stanu radia.

#### Scenario: Brak połączenia
- **GIVEN** włączone sterowanie radiem i niedziałający `rigctld`
- **WHEN** użytkownik patrzy na pasek stanu
- **THEN** pasek stanu informuje o braku połączenia z radiem

### Requirement: New QSO podąża za radiem
Gdy program jest połączony z radiem, każda zmiana częstotliwości albo emisji w radiu SHALL od razu ustawiać pola częstotliwości, pasma i emisji w New QSO. Pasmo MUST wynikać z częstotliwości. Zapisane QSO MUST mieć częstotliwość i emisję widoczne w polach w chwili zapisu.

#### Scenario: Zmiana pasma w radiu
- **GIVEN** program połączony z radiem ustawionym na 14 025,0 kHz CW
- **WHEN** operator przestraja radio na 7 012,5 kHz
- **THEN** New QSO pokazuje częstotliwość 7012,5 kHz i pasmo 40M bez działania w programie

### Requirement: Ręczna zmiana pól przy połączonym radiu
Przy połączonym radiu użytkownik SHALL móc zmienić pola częstotliwości, pasma i emisji ręcznie. Ręczna wartość MUST obowiązywać do następnej zmiany odpowiedniej wartości w radiu i MUST NOT być nadpisywana przez kolejne odczyty, które nie zmieniły wartości w radiu.

#### Scenario: Wpis z innego pasma
- **GIVEN** radio na 14 025,0 kHz, połączone z programem
- **WHEN** użytkownik wpisuje w New QSO częstotliwość 3 525 kHz i zapisuje QSO
- **THEN** QSO ma częstotliwość 3 525 kHz, mimo że radio nadal stoi na 14 025,0 kHz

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

### Requirement: Karta Radio w Ustawieniach
Okno Ustawień SHALL mieć kartę Radio z ustawieniami: sterowanie radiem włączone albo wyłączone (domyślnie wyłączone), adres i port `rigctld`, odstęp odczytu. Zmiany MUST działać od razu: zmiana adresu albo portu zrywa połączenie i łączy się pod nowy adres.

#### Scenario: Włączenie sterowania
- **GIVEN** wyłączone sterowanie radiem i działający `rigctld`
- **WHEN** użytkownik włącza sterowanie na karcie Radio
- **THEN** program łączy się z radiem bez ponownego uruchamiania, a pasek stanu pokazuje częstotliwość radia

### Requirement: Nadawanie CW przez radio
Gdy radio jest połączone, a emisja w New QSO to CW, program SHALL wysyłać komunikaty z klawiszy F i ESM do radia jako tekst do nadania telegrafią. Gdy radio nie jest połączone albo emisja nie jest CW, program MUST NOT wysyłać tekstu i MUST pokazać w oknie New QSO, dlaczego komunikat nie został nadany; ESM MUST nadal zapisywać QSO.

#### Scenario: Komunikat CW
- **GIVEN** połączone radio, emisja CW, tryb Run
- **WHEN** użytkownik naciska F1
- **THEN** radio nadaje telegrafią treść komunikatu F1

#### Scenario: Komunikat bez radia
- **GIVEN** brak połączenia z radiem, tryb Run, wpisany znak i odebrana wymiana
- **WHEN** użytkownik naciska Enter
- **THEN** program zapisuje QSO i pokazuje, że komunikat nie został nadany z powodu braku połączenia z radiem

### Requirement: Przerwanie nadawania
Esc w oknie New QSO SHALL przerywać nadawany komunikat CW. Gdy nic nie jest nadawane, Esc MUST działać jak dotąd (czyści pola łączności).

#### Scenario: Przerwanie CQ
- **GIVEN** radio nadaje komunikat F1
- **WHEN** użytkownik naciska Esc
- **THEN** radio przestaje nadawać, a pola łączności pozostają bez zmian

### Requirement: Szybkość CW
Program SHALL pokazywać szybkość CW w układzie Contest i pozwalać ją zmieniać klawiszami PgUp i PgDn o 2 WPM, w zakresie od 10 do 50 WPM, ustawiając ją w radiu. Szybkość MUST być zapamiętana lokalnie.

#### Scenario: Szybciej
- **GIVEN** połączone radio i szybkość 26 WPM
- **WHEN** użytkownik naciska PgUp
- **THEN** okno pokazuje 28 WPM, a radio nadaje kolejne komunikaty z szybkością 28 WPM
