## MODIFIED Requirements

### Requirement: Indeks K i SFI
Okno Mapa SHALL pokazywać w prawym dolnym rogu mapy krótki napis z ważnymi wartościami planetarnego indeksu K (Kp), dobowego indeksu A (Ap) i strumienia słonecznego 10,7 cm (SFI), bez czasu pomiaru, z danych pobranych albo z lokalnej kopii. Liczby MUST mieć kropkę dziesiętną bez względu na język i ustawienia regionalne systemu. Wartość nieważna (wymaganie „Ważność pogody kosmicznej”) MUST NOT być pokazywana; gdy nieważne są wszystkie, napisu nie ma.

#### Scenario: Aktualne wartości
- **GIVEN** interfejs po polsku, pobrane dane: Kp 2,33 za okres 09–12 UTC, Ap 6 za wczoraj i SFI 145 z pomiaru o 20:00 UTC wczoraj, mapa 600 × 300 px, godzina 13:00 UTC
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** w prawym dolnym rogu mapy widać „K 2.3 · A 6 · SFI 145” bez czasu pomiaru

#### Scenario: Nieważny indeks K
- **GIVEN** lokalna kopia z Kp za okres zakończony o 12:00 UTC, ważnym Ap i ważnym SFI, brak sieci
- **WHEN** zegar pokazuje 15:31 UTC
- **THEN** napis pokazuje tylko A i SFI, bez K i bez oznaczenia „nieaktualne”

#### Scenario: Stare dane
- **GIVEN** lokalna kopia z pomiarami sprzed 2 dni i brak sieci
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** na mapie nie ma napisu z pogodą kosmiczną, a mapa działa normalnie

#### Scenario: Brak danych
- **GIVEN** pierwsze uruchomienie programu bez sieci, brak lokalnej kopii
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** na mapie nie ma napisu z indeksem K i SFI, a mapa działa normalnie

### Requirement: Odświeżanie indeksu K i SFI
Program SHALL odświeżać pogodę kosmiczną (K, A i SFI) co 15 minut według zasad pobierania danych w tle. Okno Mapa MUST pokazać nowe wartości od razu po pobraniu i MUST ukryć wartość najpóźniej minutę po utracie ważności, bez ponownego otwierania okna.

#### Scenario: Nowe wartości przy otwartej Mapie
- **GIVEN** otwarte okno Mapa z wartością K 2
- **WHEN** program pobiera nowe dane z wartością K 4
- **THEN** okno Mapa pokazuje K 4 bez działania użytkownika

#### Scenario: Utrata ważności przy otwartej Mapie
- **GIVEN** otwarte okno Mapa z K za okres zakończony o 12:00 UTC i brak nowszych danych
- **WHEN** mija 15:30 UTC
- **THEN** najpóźniej o 15:31 UTC napis nie zawiera K

## ADDED Requirements

### Requirement: Ważność pogody kosmicznej
Program SHALL uznawać wartość za ważną w chwili `t` tylko w jej oknie ważności:
- K: od początku 3-godzinnego okresu, którego dotyczy, do 3 h 30 min po jego końcu;
- A: od początku doby UT, której dotyczy, do 27 h po jej końcu;
- SFI: od chwili pomiaru do 26 h po niej.
Dobowe Ap MUST pochodzić z ostatniej pełnej doby w pliku NOAA; wiersz bieżącej doby z brakującymi wartościami MUST być pomijany. Ta sama reguła MUST obowiązywać na mapie i przy dopisywaniu wartości do QSO.

#### Scenario: Granica ważności K
- **GIVEN** Kp za okres 09–12 UTC
- **WHEN** program sprawdza ważność o 15:30 UTC i o 15:31 UTC
- **THEN** o 15:30 wartość jest ważna, a o 15:31 nie

#### Scenario: SFI przez noc
- **GIVEN** ostatni pomiar SFI o 22:00 UTC wczoraj
- **WHEN** program sprawdza ważność o 18:00 UTC dziś, przed publikacją dzisiejszych pomiarów
- **THEN** SFI jest ważny, a po 00:00 UTC jutro przestaje być ważny

#### Scenario: Niepełna bieżąca doba
- **GIVEN** plik dobowy z pełnym wierszem 20 grudnia (Ap 6) i niepełnym 21 grudnia
- **WHEN** program odczytuje plik
- **THEN** Ap to 6 za 20 grudnia, ważne do 03:00 UTC 22 grudnia
