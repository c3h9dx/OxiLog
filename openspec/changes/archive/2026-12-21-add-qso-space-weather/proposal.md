## Uzasadnienie

Mapa pokazuje indeks K i SFI, ale QSO ich nie zapisują, choć ADIF ma na to pola `SFI`, `K_INDEX` i `A_INDEX`. Dzisiejsze progi ważności (K 12 h, SFI 48 h) nie pasują do rytmu publikacji NOAA: K dotyczy okresu 3-godzinnego, a SFI jest mierzony w oknie około 17–22 UTC. Napis na mapie używa też przecinka dziesiętnego w polskim interfejsie, a wartości są podawane w formacie ADIF i NOAA z kropką.

## Zakres zmian

- Napis na mapie zawsze używa kropki dziesiętnej, niezależnie od języka i ustawień regionalnych systemu, np. „K 2.3 · A 6 · SFI 145”.
- Napis na mapie zawiera także dobowy planetarny indeks A (Ap). Program pobiera go z dobowego pliku NOAA (`daily-geomagnetic-indices.txt`) z ostatniej pełnej doby UT.
- Nowe progi ważności:
  - K: 3 h 30 min od końca okresu 3-godzinnego, którego dotyczy;
  - A: 27 h od końca doby UT, której dotyczy (doba plus zapas na publikację);
  - SFI: 26 h od pomiaru, co pokrywa nocną przerwę w pomiarach i opóźnienie publikacji.
- **BREAKING:** wartość po progu nie jest pokazywana na mapie, zamiast pokazywania jej z oznaczeniem „nieaktualne”. Gdy nieważne są wszystkie trzy wartości, napisu nie ma.
- Odświeżanie pogody kosmicznej zmienia się z co 3 h na co 15 min, żeby nowy K pojawiał się tuż po końcu okresu, w granicach progu.
- QSO zapisane w New QSO i z WSJT-X dostają SFI, K i A, gdy wartość jest ważna w chwili QSO. K i SFI są zaokrąglane do liczby całkowitej, jak wymaga ADIF. Rekord z WSJT-X, który ma własne wartości, zachowuje je.
- Nowe kolumny `sfi`, `k_index` i `a_index` w `qso`. Import i eksport ADIF przenoszą pola `SFI`, `K_INDEX` i `A_INDEX` w tych kolumnach, a nie w `adif_extra`. Import nie dopisuje wartości, których nie ma w pliku.
- Wpisy w Dzienniku:
  - INFO o aktualizacji podaje K, A i SFI;
  - INFO, gdy wartość traci ważność;
  - DEBUG z wartościami dopisanymi do QSO albo z powodem pominięcia.

## Funkcje

### Nowe funkcje

### Zmieniane funkcje

- `map-view`: napis z K, A i SFI, kropka dziesiętna, progi ważności, ukrywanie nieważnych wartości, odświeżanie co 15 min.
- `online-data`: start bez sieci pokazuje tylko ważne wartości z kopii.
- `app-log`: wpisy o aktualizacji, utracie ważności i dopisaniu wartości do QSO.
- `qso-logging`: SFI, K i A w zapisanym QSO.
- `adif-exchange`: pola `SFI`, `K_INDEX` i `A_INDEX` w imporcie i eksporcie.

## Wpływ

- `space_weather.rs`: trzeci adres, odczyt Ap, progi i napis.
- Zapis QSO w New QSO i z WSJT-X.
- Mapowanie ADIF, schemat `0001_init.sql` i widok w `0008_adif_extra.sql`, bez migracji.
- Model QSO w core i tłumaczenia (usunięcie klucza „nieaktualne”).
- Testy i README.

Lokalna kopia `space-weather.json` w starym formacie, bez Ap, nie da się odczytać. Program pobierze wtedy dane od nowa; zgodność wstecz nie jest wymagana przed 1.0.0.
