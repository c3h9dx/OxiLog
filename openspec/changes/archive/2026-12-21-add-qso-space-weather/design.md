## Kontekst

Moduł `space_weather.rs` pobiera Kp (`noaa-planetary-k-index.json`) i SFI (`f107_cm_flux.json`) jako zbiór `space-weather` co 3 h. Zapisuje ostatnie wartości z czasem (`kp_time` to koniec okresu) i oznacza je jako nieaktualne po 12 h (K) albo 48 h (SFI). Napis na mapie zamienia kropkę na przecinek po polsku. Mapa odświeża się co 60 s (`MapTick`). QSO nie mają kolumn na pogodę kosmiczną, więc `SFI`, `K_INDEX` i `A_INDEX` z importu trafiają do `adif_extra`.

Rytm danych NOAA (sprawdzony na plikach z 18 i 21 grudnia 2026):
- Kp jest publikowany po końcu każdego 3-godzinnego okresu.
- SFI z Penticton to trzy pomiary dziennie w oknie około 17–22 UTC, z około 19 h przerwy i z opóźnieniem publikacji.
- `daily-geomagnetic-indices.txt` ma 30 dni, ostatni wiersz bieżącej doby jest niepełny (brakujące Kp to `-1`), a planetarne Ap jest w trzecim bloku kolumn.

## Cele i granice

- Jedna reguła ważności dla mapy i dla zapisu QSO.
- Bez nowych pól w formularzach New QSO i Edycji QSO. Wartości widać w eksporcie, a Edycja je zachowuje.
- Bez dopisywania wartości do QSO z importu ADIF ani do QSO zapisanych wcześniej.

## Decyzje

- **Okna ważności zamiast progu wieku.** `SpaceWeather` przechowuje dla każdej wartości początek i koniec jej okresu:
  - K: koniec okresu minus 3 h oraz koniec okresu;
  - A: północ UT doby i północ następnej doby;
  - SFI: czas pomiaru, dwa razy.
  Funkcja `valid_at(field, t)` sprawdza `początek ≤ t ≤ koniec + zapas`, gdzie zapas wynosi 30 min dla K, 27 h dla A i 26 h dla SFI. Ta sama funkcja służy mapie (`t` = teraz) i zapisowi QSO (`t` = czas QSO). Dzięki temu QSO z czasem z przeszłości nie dostaje dzisiejszych wartości. Odrzucona alternatywa: jeden próg „wiek od teraz”, bo dopisywałby bieżące wartości do QSO wpisanych wstecz.
- **Ap z ostatniej pełnej doby.** Parser bierze wiersze daty `RRRR MM DD`. Ap to pierwsza liczba trzeciego bloku: 8 wartości Kp tworzy blok, a planetarne A jest przed nim. Parser pomija wiersze, w których A albo któreś z 8 Kp jest ujemne, i bierze najnowszy pełny. Kolumny są szukane od końca wiersza, bo bloki Fredericksburg i College mają zlepione wartości `-1`.
- **Odświeżanie co 15 min.** Trzy małe pliki (w sumie około 25 kB). Przy odstępie 3 h nowy K czekałby do 3 h po końcu okresu, czyli przekroczyłby próg 3 h 30 min. Ponawianie po błędzie jest już ograniczone odstępem zbioru.
- **Utrata ważności w Dzienniku.** Stan aplikacji pamięta, które pola już zgłosiły utratę ważności. Przy `MapTick` i po każdym pobraniu sprawdza je ponownie: przy przejściu z ważnego na nieważne dodaje jeden wpis INFO, a po nowych danych zeruje znacznik.
- **Kolumny w `qso`.** `sfi INTEGER`, `k_index INTEGER` i `a_index INTEGER` w `0001_init.sql` oraz w widoku w `0008_adif_extra.sql`, bez nowej migracji. Odwzorowanie ADIF sprawdza zakresy (0–300, 0–9, 0–400). Wartość spoza zakresu zostaje polem dodatkowym, jak inne niepoprawne wartości.
- **Dopisywanie w aplikacji, nie w core.** Core przyjmuje gotowe wartości w `NewQso`, a pogoda kosmiczna żyje w aplikacji. `submit_qso` wypełnia pola z `app.space_weather`. Ścieżka WSJT-X uzupełnia tylko pola nieobecne w rekordzie `LoggedADIF` przed zapisem. Zaokrąglenie Kp (`2.33 → 2`, `2.67 → 3`) i SFI robi `f32::round`.
- **Napis.** `label` składa tylko ważne części w kolejności K, A, SFI, z separatorem „ · ”. Kp ma jedną cyfrę po kropce bez zbędnego zera („2.3”, „3”) dla każdego języka. Klucz `map-space-weather-stale` znika. Klucz `map-space-weather` dostaje jedną gotową treść i wraca `None`, gdy nie ma żadnej ważnej wartości.

## Ryzyka

- [NOAA zmienia format pliku dobowego] → Parser zwraca błąd „unknown format”, a kopia z poprzednimi wartościami zostaje. Test na pliku wzorcowym z 21 grudnia 2026 sprawdza format.
- [Opóźnienie publikacji SFI dłuższe niż 26 h minus 19 h przerwy] → SFI na krótko znika z mapy i z QSO. Lepiej pominąć wartość, niż zapisać nieaktualną.
- [Stara kopia `space-weather.json` bez Ap] → Kopii nie da się odczytać i program pobiera dane od nowa. Bez sieci napisu nie ma do pierwszego pobrania.
