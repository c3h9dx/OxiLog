## Kontekst i cel

Import w `adif/map.rs` i odczyt Hamlib w `band.rs` sprowadzają obie wstęgi do SSB. Eksporter używa funkcji strojenia radia do odtworzenia wstęgi. Ustalenie rzeczywistej emisji wymaga zachowania informacji ze źródła.

## Decyzje

- W polu `qso.mode` przechowywać najdokładniejszą podaną emisję. W ADIF pierwszeństwo ma niepuste SUBMODE, następnie MODE. Istniejące QSO z samym SSB zachowują tę wartość.
- W tabeli mapowania eksportu przypisać USB i LSB do rodziny SSB. Ogólne SSB przechodzi przez zwykłą ścieżkę emisji bez podtrybu.
- Przy odczycie Hamlib odróżnić jawne SSB od braku rozpoznanej emisji. Sam brak danych o emisji nie uzasadnia ustawienia SSB. Tryby PKTUSB i PKTLSB zachowują emisję cyfrową w formularzu.
- Regułę częstotliwości stosować przy wysyłaniu polecenia strojenia dla ogólnego SSB. Jawna wstęga ma pierwszeństwo także na nietypowym dla niej paśmie.

- Jedna funkcja w `band.rs` zamienia emisję z logu na parę ADIF `MODE` i `SUBMODE` (USB → SSB/USB, FT4 → MFSK/FT4, SSB → SSB bez podtrybu). Używają jej eksport ADIF, sprawdzanie dozwolonych emisji zawodów i eksport Cabrillo, więc reguła „emisja albo jej emisja ogólna” jest w jednym miejscu. Alternatywa z osobnym wyjątkiem USB/LSB w kodzie zawodów powielałaby tabelę podtrybów ADIF.

## Weryfikacja

Próba importu i ponownego eksportu na przeciwnych do zwyczajowych wstęgach ujawni przypadkowe użycie reguły strojenia. Osobny przypadek z samym SSB sprawdzi, czy eksport nie dodaje informacji.
