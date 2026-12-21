## 1. Wymiana ADIF

- [x] 1.1 Zachować USB, LSB i SSB przy imporcie. W eksporcie przypisać jawne wstęgi do MODE=SSB i usunąć dobór SUBMODE według pasma.
- [x] 1.2 Sprawdzić import do bazy i ponowny eksport SSB/USB na 40 m, SSB/LSB na 20 m, samodzielnych MODE=USB i MODE=LSB oraz MODE=SSB bez SUBMODE. Potwierdzić wpisy INFO i brak ostrzeżenia dla ogólnego SSB.

## 2. Sterowanie radiem

- [x] 2.1 Zachować w formularzu emisję zgłoszoną przez radio. Przetestować zmianę USB → LSB → SSB na jednej częstotliwości, zapis QSO i odczyt PKTUSB przy ręcznie wybranym FT8.
- [x] 2.2 Przy strojeniu respektować jawne USB i LSB. Sprawdzić nietypowe kombinacje pasma i wstęgi oraz dotychczasowe strojenie dla ogólnego SSB, w tym na 60 m.

## 3. Zawody

- [x] 3.1 Dodać w `band.rs` jedną funkcję zamiany emisji na parę ADIF MODE/SUBMODE i użyć jej w eksporcie ADIF, w dozwolonych emisjach zawodów (zapis QSO, wynik, wejście w tryb Contest) i w Cabrillo. Przetestować USB w CQ WW SSB (zapis i wynik), zachowanie LSB przy wejściu w zawody i odmowę dla FT8.

## 4. Dokumentacja

- [x] 4.1 Uaktualnić opisy importu i eksportu w README, przeglądzie schematu ADIF i dokumentacji wysyłki do Club Log.
