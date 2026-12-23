# Spec Delta

## ADDED Requirements

### Requirement: Emisja radia z listy w New QSO
Wybór emisji z listy w układzie Contest SHALL przestawiać połączone radio na tę emisję bez zmiany częstotliwości, według zasad przestrajania radia z programu. Dla ogólnego SSB wstęga MUST wynikać z częstotliwości radia. Gdy radio pracuje już w wybranej emisji, także w dowolnej wstędze przy wyborze SSB, program MUST NOT wysyłać polecenia. Bez połączonego radia wybór MUST zmieniać tylko New QSO, bez błędu.

#### Scenario: Przejście na SSB
- **GIVEN** aktywne zawody SP DX, połączone radio na 7 012,5 kHz w CW
- **WHEN** operator wybiera w New QSO emisję SSB
- **THEN** radio przechodzi na LSB i zostaje na 7 012,5 kHz, a po jego odczycie New QSO pokazuje LSB

#### Scenario: Radio już w wybranej emisji
- **GIVEN** aktywne zawody SP DX, połączone radio na 14 200 kHz w LSB
- **WHEN** operator wybiera w New QSO emisję SSB
- **THEN** radio pozostaje w LSB

#### Scenario: Emisja cyfrowa
- **GIVEN** aktywne zawody PGA-DIGI, połączone radio w LSB
- **WHEN** operator wybiera w New QSO emisję PSK
- **THEN** radio dostaje emisję PKTUSB, a New QSO nadal pokazuje PSK

#### Scenario: Wybór bez radia
- **GIVEN** aktywne zawody SP DX i brak połączenia z radiem
- **WHEN** operator wybiera w New QSO emisję SSB
- **THEN** New QSO pokazuje SSB, a program nie zgłasza błędu

## MODIFIED Requirements

### Requirement: Ręczna zmiana pól przy połączonym radiu
Przy połączonym radiu użytkownik SHALL móc zmienić częstotliwość i emisję w New QSO ręcznie, a w układzie Standard także pasmo. Ręczna wartość MUST obowiązywać do następnej zmiany odpowiedniej wartości w radiu i MUST NOT być nadpisywana przez kolejne odczyty, które nie zmieniły wartości w radiu.

#### Scenario: Wpis z innego pasma
- **GIVEN** radio na 14 025,0 kHz, połączone z programem
- **WHEN** użytkownik wpisuje w New QSO częstotliwość 3 525 kHz i zapisuje QSO
- **THEN** QSO ma częstotliwość 3 525 kHz, mimo że radio nadal stoi na 14 025,0 kHz

#### Scenario: Radio nie przyjmuje emisji
- **GIVEN** aktywne zawody SP DX i połączone radio w CW
- **WHEN** operator wybiera w New QSO emisję SSB, a radio odrzuca polecenie i nadal zgłasza CW
- **THEN** New QSO zachowuje SSB do następnej zmiany emisji w radiu
