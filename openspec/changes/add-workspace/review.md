# Przegląd zmiany add-workspace

## 1.1 Spike: okna systemowe na macOS

Wyniki w `design.md` (Risks): menu działa przy fokusie w każdym oknie, 0 ms CPU w 30 s przy trzech oknach,
drzewo dostępności tylko w oknie głównym (ograniczenie eframe 0.38.1; decyzja: tryb jednookienkowy
domyślny i w pełni dostępny, D9).

## 2.3 Interfejs po angielsku (macOS, HLog.app)

Język przełączony w Ustawieniach (karta Ogólne) na English, bez ponownego uruchamiania.

| Miejsce | Wynik |
|---|---|
| Ekran startowy (Nowy log, Istniejący log, backendy) | po angielsku |
| Okno Ustawień (karty, opisy, tryb okien) | po angielsku |
| Menu w oknie (Log, Operator, Settings) | po angielsku |
| Menu natywne macOS (About/Hide/Quit HLog, Change operator…) | po angielsku od razu po zmianie (`set_text`) |
| Okno główne z otwartym logiem: pola wpisu, tabela, podgląd, pasek stanu | po angielsku, zrzut `review/2.3-en-glowne-okno.png` |
| Komunikat błędu rdzenia (brak znaku) | po angielsku, sprawdzone testem `i18n::tests::komunikat_bledu_walidacji` |
| Język i nazwa stanowiska po ponownym uruchomieniu | zachowane |

Uwagi:
- Etykieta przycisku zamknięcia okien egui dla czytnika ekranu („Close window”) pochodzi z egui i nie jest tłumaczona.
- Automatyczne klikanie w tle: menu egui rozwinięte przez narzędzie zostaje otwarte i blokuje kolejne kliknięcia;
  to ograniczenie testu w tle, nie programu (do ręcznego sprawdzenia przy 9.1).

## 3.2 Okno Ustawień

Sprawdzone ręcznie w trybie jednookienkowym: przełączanie kart Profile QSO / Stanowisko / Ogólne,
karta Profile QSO bez logu pokazuje informację o wymaganym logu, nazwa stanowiska dłuższa niż 32 znaki
nie jest zapisywana i program pokazuje limit, nazwa RUN1 pojawia się w pasku stanu i przetrwa ponowne
uruchomienie.

Tryb wielookienkowy: „Ustawienia…” z menu programu otwiera osobne okno systemowe „Ustawienia – HLog”
(karty działają, aktywny profil ustawiony z tego okna od razu widać w pasku stanu okna New QSO).
Wybranie „Osobne okna” na karcie Ogólne przełącza tryb od razu, a okno Ustawień staje się oknem systemowym.

## 3.3 Profile QSO w Ustawieniach

Ustawienia bez logu: sprawdzone przy 3.2. Edycja z karty Profile QSO (podokno Ustawień), log testowy
z jednym QSO zapisanym na profilu „Domyślny”: zmiana lokatora KN09AB → KN09AC pokazuje okno „Potwierdź zmianę”
z liczbą 1 powiązanego QSO; po potwierdzeniu komunikat „Zapisano Profil QSO (zmienione QSO: 1)”.
Profil bez powiązanych QSO zapisuje się bez pytania („zmienione QSO: 0”).

## 3.4 Język

Zmiana języka w czasie pracy: sprawdzona przy 2.3 (wszystkie okna i menu macOS od razu).
Pierwsze uruchomienie: bez pliku ustawień, system z językami `pl-PL, en-PL` → interfejs po polsku,
w ustawieniach zapisany `lang: Some(pl)`.

## Grupa 4: warstwa okien

Log testowy: 300 QSO z przykładu `generate`. Sprawdzone na spakowanym HLog.app.

| Scenariusz | Wynik |
|---|---|
| Podokna wewnątrz okna głównego | New QSO i Log jako podokna, pasek stanu na dole okna głównego |
| Otwarcie zamkniętego okna z menu | „Okno → Last QSO” otwiera podokno; znaczniki ✓ w menu „Okno” zgodne z otwartymi oknami |
| Przełączenie trybu z menu | „Okno → Osobne okna” w obie strony; okno główne zmienia rozmiar (880×262 ↔ 1280×832) |
| Okna jako osobne okna systemowe | „New QSO – HLog” (główne, z paskiem stanu), „Log – HLog”, „Last QSO – HLog”, „Ustawienia – HLog” |
| Zamknięcie innego okna | przycisk zamknięcia okna Log je ukrywa, program działa; ponowne otwarcie z menu w tym samym miejscu |
| Zamknięcie okna głównego | program kończy pracę, tryb okien zapisany |
| Przełączenie zachowuje wpisane dane | znak DL5XYZ wpisany w trybie jednookienkowym jest w oknie New QSO po przełączeniu |
| Osobne układy obu trybów | po powrocie do trybu jednookienkowego podokna w położeniach tego trybu, okna systemowe w swoich |
| Odtworzenie układu po ponownym uruchomieniu | tryb wielookienkowy: te same okna, położenia i rozmiary |
| Drzewo dostępności (narzędzie AX), tryb jednookienkowy | grupy „Pasek stanu”, „Obszar roboczy”, „New QSO”, „Log” (w nim „Podgląd QSO”, „Lista QSO”), „Ustawienia”; brak elementów „unknown” |

Poprawki wprowadzone podczas sprawdzania:
- okno systemowe Log rysuje własne panele bez zagnieżdżonego panelu centralnego (nagłówek tabeli był przycięty);
- tytuł okna głównego w trybie wielookienkowym to „New QSO – HLog”;
- obszar przeciągania paska tytułu podokna jest ukryty przed czytnikiem ekranu (był czytany jako „unknown”);
- panele okna Log mają nazwy dla czytnika ekranu;
- ponownie otwarte okno wraca na ostatnie miejsce (test `ponownie_otwarte_okno_wraca_na_ostatnie_miejsce`);
- po przełączeniu trybu prostokąt okna głównego zapisuje się dopiero, gdy system zmieni rozmiar okna
  (wcześniej układ nowego trybu dostawał rozmiar starego);
- ekran startowy przewija się w małym oknie głównym trybu wielookienkowego;
- edytor Profilu QSO mieści się w oknie, w którym jest rysowany (okno Ustawień w trybie wielookienkowym).

Ograniczenie narzędzia: w oknach systemowych (viewportach) automatyczne wpisywanie nie działa, bo nie mają
drzewa dostępności (D9); scenariusze z wpisywaniem sprawdzone w trybie jednookienkowym.

## Grupa 5: rdzeń (lokator korespondenta, edycja QSO, wiersze listy)

- 5.1: migracja `0002_grid.sql` (kolumna `qso.grid`, widok `qso_effective` odtworzony). Testy migracji:
  pusta baza → 2, baza w wersji 1 z profilem i QSO → 2 bez utraty danych (dziedziczenie działa),
  wersja 99 → `SchemaTooNew`. `docs/schema.md` opisuje wersję 2, historię wersji i regułę lokatora.
- 5.2: lokator korespondenta w `NewQso`/`Qso`, walidacja Maidenhead (`Invalid::NotAGrid`), wielkie litery.
  Testy: „Zapis lokatora korespondenta”, „Niepoprawny lokator”, długości 2/4/6/8 i przypadki błędne.
- 5.3: `Logbook::edit_qso` i `Request::EditQso` (z `QsoEdit`): ta sama walidacja co zapis plus czas UTC
  (`Invalid::NotAUtcTime`); operator, profil i pola stacji bez zmian. Testy: „Poprawka znaku”,
  „Usunięcie wymaganego pola”, błędny czas, lokator, brak pasma i częstotliwości, nieistniejące QSO.
- 5.4: `QsoRow` (kolumny okna Log, nazwa profilu, maska nadpisań `station_call`/`my_grid`),
  `Request::ListQsoRows` i `Request::QsoRow`. Test zgodności wierszy z pełnym `Qso`.

Pomiar (przykład `load_rows`, release, ten komputer z macOS, log ze 100 000 QSO z przykładu `generate`):

| Wariant | Czas wczytania | RSS procesu po wczytaniu |
|---|---|---|
| `fetch_all` (pierwsza wersja) | ~0,40 s | 246 MB |
| odczyt strumieniowy (wersja końcowa) | ~0,55 s | 56 MB |

Pierwsza wersja przekraczała limit 150 MB, bo trzymała naraz wszystkie surowe wiersze bazy;
odczyt strumieniowy (`futures-util`, już w drzewie zależności przez sqlx) mieści się z zapasem.

## Grupa 6: okno New QSO

- 6.3 „Próba zapisu bez profilu”: okno pokazuje informację o braku profilu i przycisk „Profile QSO w Ustawieniach…”;
  zapis jest odrzucony, Ustawienia otwierają się na karcie Profile QSO, pasek stanu pokazuje komunikat.
- 6.1: pola łączności w dwóch wierszach (znak, częstotliwość, pasmo, emisja / RST, lokator korespondenta, Zapisz),
  wybór aktywnego profilu z listy; po ustawieniu profilu SOTA sekcja danych stacji pokazuje jego wartości
  jako podpowiedzi (SP9XYZ/P, SP/BZ-001, 5 W).
- Sprawdzone ręcznie przez użytkownika: wybór profilu z listy w New QSO („Zmiana profilu na SOTA”),
  „Zapis Enterem” (Tab, Enter, kursor wraca do znaku), „Kolejne QSO na tej samej częstotliwości”, Esc.
- Poprawka w trakcie: pola danych stacji liczone w `Grid` poszerzały okno New QSO z każdą klatką;
  wiersze mają teraz stałą kolumnę nazwy, a pole zajmuje resztę wiersza.

## Grupa 7: okna Log, Last QSO i Edycja QSO

- Okna Log i Last QSO pracują na wspólnej liście lekkich wierszy (`QsoRow`); okno Log trzyma tylko indeksy
  po filtrze i sortowaniu, przeliczane po zmianie listy, filtra albo sortowania (moduł `listview`, bez UI).
- 7.1 „Nowe QSO na liście”: po zapisie w New QSO licznik 40 → 41 łączności, nowe QSO pojawia się w tabeli
  bez odświeżania (zaznaczone). Kolumny jak w specyfikacji, nadpisane pola stacji wyróżnione.
- 7.2: sortowanie kliknięciem nagłówka (▲/▼), wyszukiwanie fragmentu znaku, filtry pasma, emisji, Profilu QSO,
  operatora i zakresu dat, „Wyczyść filtry”, licznik „10 łączności z 40”. Testy jednostkowe scenariuszy;
  wydajność (release): sortowanie i filtr na 100 000 wierszy 27 ms (limit 0,5 s).
- 7.3 „Wcześniejsze łączności ze stacją”: znak `dl1def` w New QSO → Last QSO pokazuje 2 QSO z DL1DEF,
  od najnowszych; test jednostkowy doboru wierszy (dokładny znak, pusty znak = pusta lista).
- 7.4: okno Edycja QSO (dwuklik w Log i Last QSO): pola łączności, nadpisania danych stacji z podpowiedzią
  wartości z profilu, ↺ cofa nadpisanie; zapis pól łączności, potem zmian nadpisań, potem odświeżenie wiersza.
  Dwukliku nie da się wykonać narzędziem w tle (wiersze tabeli nie mają akcji dostępności): sprawdzone ręcznie
  przez użytkownika.
- Decyzja użytkownika: panel podglądu QSO po prawej stronie okna Log usunięty jako zbędny; nadpisania pól
  stacji widać w kolumnach listy i w oknie Edycja QSO. Scenariusz „Rozróżnienie pól w podglądzie QSO”
  (qso-logging) przeniesiony na okno Edycja QSO i uzupełniony o wyróżnienie na liście (MODIFIED w delcie).

Uwaga: przy pierwszym uruchomieniu w tej rundzie drzewo dostępności okna głównego było puste
(tylko przyciski systemowe okna) i pozostało takie do ponownego uruchomienia; po ponownym uruchomieniu
działało poprawnie przy otwartych oknach Log, Last QSO i Ustawienia. Do obserwacji przy 9.2.

## Grupa 8: start z ostatnim logiem

Sprawdzone na HLog.app z kopią ustawień (ustawienia użytkownika przywrócone po teście):

- „Log wskazany przy uruchomieniu”: start z `codzienny.hlog` w argumencie → log otwarty, w app.ron
  `last_log` = codzienny.hlog.
- „Start z ostatnim logiem”: start bez argumentu → otwarty codzienny.hlog (7 QSO), bez pytań.
- „Ostatni log usunięty z dysku”: plik usunięty → ekran wyboru logu z komunikatem „Nie znaleziono ostatnio
  używanego logu: …”; przycisk „Otwórz ostatni” ukryty, bo pliku nie ma.
- Dodatkowo błąd otwarcia (plik, który nie jest bazą) → ekran wyboru logu z przyczyną z rdzenia;
  przycisk „Otwórz ostatni” zostaje do ponowienia próby.
- Pierwsze uruchomienie bez żadnego logu: komunikat, że ta kopia programu nie pracowała jeszcze z logiem.
