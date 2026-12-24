# Projekt: kolumny ADIF z ustaloną listą wartości

## Context

- W `0001_init.sql` listy ADIF mają tylko `qsl_sent`, `qsl_rcvd` i `qsl_sent_via`. `cont`, `prop_mode`, `band_rx`, `dxcc`, `cqz`, `ituz` i stany wysłania sprawdza sam program. `band`, `my_dxcc`, `my_cq_zone` i `my_itu_zone` nie są sprawdzane nigdzie.
- `adif::to_qso` bierze `BAND` bez sprawdzenia, a przy częstotliwości z innego pasma odkłada `FREQ` do pól dodatkowych. Tej reguły nie opisuje żadna specyfikacja.
- Potwierdzenie w modelu to `Confirmation { rcvd: bool, date }`, więc stanów R i I nie da się zapisać, choć `qsl_rcvd` je dopuszcza. W API synchronizacji to też wartość logiczna.
- `validate_qso` jest wspólna dla New QSO, Edycji QSO, importu, WSJT-X i synchronizacji.
- Listy sprawdzono z ADIF 3.1.8. `BANDS` i `PROP_MODES` w `band.rs` są z nimi zgodne.

## Goals / Non-Goals

**Goals:**

- Baza jako ostatnia kontrola wartości, także dla innych programów. Użytkownik dostaje czytelny błąd z walidacji programu, a nie z bazy.
- Jedna lista wartości w kodzie i test, że baza ma tę samą.

**Non-Goals:**

- Zgodność pasma z częstotliwością ani dat ze stanami w bazie. Pilnuje ich program.
- Przenoszenie istniejących logów.

## Decisions

### D1. `CHECK` w tabelach i `STRICT`

| Kolumny | Ograniczenie |
|---|---|
| `band`, `band_rx` | `IN` z 33 pasmami ADIF, wielkimi literami |
| `prop_mode` | `IN` z 20 kodami ADIF |
| `cont` | `IN ('AF','AN','AS','EU','NA','OC','SA')` |
| `dxcc`, `my_dxcc` | `BETWEEN 0 AND 999` |
| `cqz`, `my_cq_zone` | `BETWEEN 1 AND 40` |
| `ituz`, `my_itu_zone` | `BETWEEN 1 AND 90` |
| `stx`, `srx` | `>= 0` |
| `lotw_qsl_rcvd`, `eqsl_qsl_rcvd` | `NOT NULL DEFAULT 'N'`, `IN ('Y','N','R','I')` |
| `lotw_qsl_sent`, `eqsl_qsl_sent` | `NOT NULL DEFAULT 'N'`, `IN ('Y','N','R','Q','I')` |
| `clublog_qso_upload_status` | `IN ('Y','N','M')`, NULL = „do wysłania” |

`CHECK` przepuszcza NULL, więc kolumny bez `NOT NULL` nadal mogą nie mieć wartości. Kolumny `my_*` mają to samo ograniczenie w `qso` i `qso_profile`.

Wszystkie tabele dostają `STRICT`. Bez niego tekst w `freq_hz` przechodzi przez `CHECK (freq_hz > 0)`, bo SQLite uznaje tekst za większy od liczby. Schemat używa tylko typów `TEXT`, `INTEGER` i `REAL`, które `STRICT` dopuszcza.

Test schematu zapisuje do bazy każdą wartość z list w Ruście i sprawdza, że wartości spoza nich są odrzucane. Porównuje też liczbę wartości w `CHECK` z listą w kodzie.

Alternatywa: tabele słownikowe z kluczem obcym. Nowe pasmo byłoby wtedy zwykłym `INSERT`, ale doszłyby dwie tabele do wspólnego kontraktu schematu i sprawdzanie klucza przy każdym zapisie. Listy zmieniają się raz na kilka lat.

### D2. Pasmo w imporcie

Jedna funkcja w `band.rs` ustala wynik z tekstu pasma i częstotliwości. Kolejność:

1. Pasmo znane: zgodne z częstotliwością albo bez niej jest przyjęte, a niezgodne to sprzeczność. Częstotliwość spoza wszystkich pasm nie przeczy pasmu.
2. Sama liczba (cyfry i najwyżej jedna kropka):
   - częstotliwość w paśmie o tej liczbie daje to pasmo (`6` i 5760 MHz to `6CM`),
   - częstotliwość w innym paśmie jest sprzecznością, jeśli liczba należy do któregokolwiek pasma ADIF; inaczej pasmo jest nieznane,
   - bez częstotliwości w paśmie program dopisuje `M`; gdy takiego pasma nie ma, pasmo jest nieznane.
3. Pasmo nieznane: pasmo z częstotliwości, a `BAND` do pól dodatkowych. Gdy częstotliwość jest poza pasmami, QSO ma samą częstotliwość. Bez częstotliwości rekord jest odrzucony.

`Reject` dostaje przypadki „nieznane pasmo” i „pasmo niezgodne z częstotliwością”. Drugi niesie pasmo z pliku i częstotliwość do komunikatu, więc typ traci `Copy`.

Dla `BAND_RX` i `FREQ_RX` ta sama funkcja poprawia liczbę bez jednostki. Sprzeczność i nieznane pasmo zostają przy obecnej regule: `FREQ_RX` albo `BAND_RX` trafia do pól dodatkowych, a QSO jest importowane. To dane pomocnicze i nie warto tracić przez nie całej łączności.

Alternatywa: najpierw dopisywać `m`, a potem porównywać z częstotliwością. `6` z 5760 MHz dałoby 6M i odrzucenie poprawnego QSO.

Dopasowanie potwierdzeń LoTW i eQSL (`qsl.rs`) zostaje bez zmian: te serwisy podają pasmo z jednostką.

### D3. Stan potwierdzenia jako litera

`Confirmation::rcvd` zmienia się z `bool` na typ wyliczeniowy: brak (N), otrzymane (Y), zamówione (R), pomijane (I). Metoda „czy otrzymane” zastępuje dotychczasowe odczyty w dyplomach, VUCC, liście i naklejkach, więc R i I nigdzie nie potwierdzają. Zapytania SQL już porównują z `'Y'`.

- **Edycja QSO** zostaje przy polu wyboru „otrzymane”. Formularz pamięta stan QSO: nieruszone pole zachowuje R albo I, zaznaczenie daje Y, a odznaczenie otrzymanego N.
- **V** przy imporcie to Y. ADIF dopuszcza V tylko w imporcie i znaczy ono potwierdzenie zaliczone do dyplomu.
- **Data** przy I zostaje polem dodatkowym, choć ADIF ją dopuszcza. Program zna datę tylko przy stanie otrzymanym.
- **Wysyłka do Club Log** nadal podaje `QSL_RCVD` i `LOTW_QSL_RCVD` tylko przy Y. Rekord powstaje z `from_qso`, więc R i I trzeba w nim pominąć.
- **API synchronizacji** przesyła literę zamiast wartości logicznej, jak już robi dla `qsl_sent`.

Zmiana `add-clublog-oqrs` ma w D1 pole `requested: bool` i test, że `LOTW_QSL_RCVD` R zostaje polem dodatkowym. Po tej zmianie stan R już istnieje, więc tam zostanie wybór „zamówiona” w Edycji QSO i pobieranie OQRS. Jej design, zadania 1.1 i 1.2 oraz wymaganie „Zamówiona karta w ADIF” trzeba dostosować przed wdrożeniem.

### D4. „Do wysłania” w LoTW i eQSL

W bazie „do wysłania” to N, tak jak domyślna wartość ADIF. W modelu zostaje `SentState::code = None`: odczyt bazy, import i synchronizacja zamieniają N z LoTW i eQSL na `None`, a zapis `None` na N. Jeden stan ma dzięki temu jeden zapis, a eksport pomija pole bez dodatkowego warunku. R i Q zostają literami.

W Club Log N znaczy „nie wysyłać”, a ADIF nie ma litery „jeszcze niewysłane”, więc „do wysłania” to nadal NULL.

### D5. Walidacja w programie

- **Pasmo:** `validate_qso` sprawdza listę pasm i zgodność z częstotliwością. Dotyczy to też synchronizacji, która odrzuca dane inne niż po walidacji. Poprawianie z D2 jest tylko w `to_qso`, przed walidacją. Komunikat o innym paśmie mówi dziś o paśmie odbioru, więc pasmo nadawania dostaje własny.
- **Dane stacji:** zakresy `my_dxcc`, `my_cq_zone` i `my_itu_zone` sprawdza `StationValues::set`. Przechodzą przez nie Profil QSO, import i API synchronizacji, a import już dziś odkłada odrzuconą wartość do pól dodatkowych.
- **Numery:** `validate_qso` i `to_qso` przyjmują `STX` i `SRX` od 0. Komunikat „musi być większe od zera” zostaje dla częstotliwości, a numery dostają komunikat o liczbie nieujemnej. Następny numer w zawodach to nadal największy plus 1, więc numeracja zaczyna się od 1.

## Risks / Trade-offs

- [Po wydaniu nowe pasmo albo kod propagacji wymaga przebudowy tabeli, bo SQLite nie zmienia `CHECK` w miejscu] → Zwykła migracja: nowa tabela, kopia danych, zamiana. Test z D1 wykryje zmianę listy tylko w jednym miejscu.
- [Import odrzuca QSO, które dotąd wchodziły: sprzeczne pasmo i częstotliwość oraz nieznane pasmo bez częstotliwości] → Rekordy są w problematycznych wpisach z przyczyną. Użytkownik poprawia je i importuje sam zapisany plik.
- [`STRICT` albo `CHECK` odrzuci zapis, którego walidacja nie objęła, i użytkownik zobaczy błąd bazy] → Pełny zestaw testów zapisuje przez wszystkie ścieżki, a walidacja ma te same zakresy co baza.
- [Istniejący log deweloperski ma wersję 8, więc otworzy się bez ograniczeń i z NULL w stanach LoTW i eQSL] → Log trzeba utworzyć od nowa, zgodnie z zasadami projektu przed pierwszą wersją.
- [Zmiana częstotliwości w Edycji QSO na inne pasmo bez zmiany pasma zablokuje zapis] → Komunikat mówi, że częstotliwość leży w innym paśmie, i wskazuje pole.
