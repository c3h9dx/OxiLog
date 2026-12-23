# Design

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- `entry_panel` w `ui.rs` rysuje osobną gałąź dla aktywnych zawodów. Emisja i pasmo są tam polami tekstowymi z komunikatem `Message::Entry`.
- `Settings::mode_list()` daje emisje z karty Emisje, a `Settings::band_map_filter()` sprawdza, czy zapisany filtr jest na liście; nieznany oznacza wszystkie emisje.
- `bandmap::mode_fits` porównuje emisje przez `mode_matches` w obie strony, więc filtr PSK już dziś pasuje do PSK31.
- `Definition::parse` odrzuca definicję z pustym `modes`. Puste `bands` oznacza wszystkie pasma.
- `Entry::set_freq` zostawia poprzednie pasmo, gdy częstotliwość jest pusta albo poza pasmami. Z `entry.band` korzystają zapis, duplikat, mnożniki i liczenie zrobionych stacji.
- `update_exchange_fields` działa po każdym komunikacie przy aktywnych zawodach.
- `RigCommand::Tune` zawsze ustawia też częstotliwość. `follow_rig` zmienia emisję tylko wtedy, gdy zmienił się odczyt z radia.
- `Entry::default_reports` wypełnia tylko puste RST, więc po zmianie emisji zostaje poprzedni raport.
- Radio, spot i `tune` ustawiają `entry.mode` bezpośrednio, bez komunikatu z formularza.

## Goals / Non-Goals

**Goals:**

- Jedno miejsce, które ustala listę emisji dla New QSO i dla Band Mapy.
- Żadnej ukrytej wartości pasma w zapisanym QSO.

**Non-Goals:**

- Zmiana `set_freq` i pola pasma w układzie Standard.
- Zmiana sposobu dopasowania spotów do filtra.

## Decisions

### D1. Lista emisji zawodów

Metoda w `App` zwraca emisje z definicji aktywnych zawodów, a przy pustej liście `settings.mode_list()`. Korzysta z niej lista w New QSO.

Pole pokazuje `entry.mode` jako wybraną wartość niezależnie od pozycji listy; lista wyboru iced na to pozwala. USB z radia nie jest więc dopisywane do listy, bo zawody SSB i tak je przyjmują.

Rozważone: zamiana USB i LSB na SSB przy wyświetlaniu. Ukryłaby to, co trafi do logu.

### D2. Filtr Band Mapy

Wybór z listy ma osobny komunikat `ContestMode(String)`. Ustawia `entry.mode` i `settings.band_map.mode_filter`. Wysyła też polecenie do radia (D7). Radio i spot nie przechodzą przez ten komunikat, więc filtra nie ruszają bez dodatkowych warunków.

Lista Band Mapy to `mode_list()` i na końcu brakujące emisje aktywnych zawodów. `band_map_filter` dostaje te emisje jako dodatkowe dozwolone wartości, a wszystkie miejsca czytające filtr, w tym skok po stacjach Ctrl/Cmd+↑ i ↓, wołają jedną metodę `App`.

Przy wyjściu z zawodów i przy zmianie zawodów program kasuje zapisany filtr, którego nie ma już na liście. Bez tego PSK wróciłoby po cichu przy następnym wejściu w PGA-DIGI. Przy starcie programu filtr nie jest kasowany, bo zawody wczytują się dopiero po otwarciu logu.

Rozważone: zaznaczanie emisji zawodów na karcie Emisje. Zmieniałoby ustawienia operatora na stałe.

### D3. Pasmo

`update_exchange_fields` na początku ustawia `entry.band` z częstotliwości, a dla pustej, błędnej albo leżącej poza pasmami wpisuje pusty tekst. Reszta kodu korzysta z `entry.band` jak dotychczas. Obejmuje to też wejście w Contest z pasmem wpisanym w układzie Standard.

`submit_qso` przy aktywnych zawodach sprawdza częstotliwość przed `allows` i zwraca istniejący tekst `error-required` z nazwą pola. Bez tego operator dostałby komunikat o paśmie, którego nie widzi. Częstotliwość poza pasmami zawodów nadal daje `contest-ineligible`.

Rozważone: zmiana `set_freq` dla obu układów. W układzie Standard można zapisać QSO z samym pasmem i to ma zostać.

### D4. Opcjonalne emisje w definicji

`modes` dostaje wartość domyślną (pusta lista), znika z warunku w `parse`, a `allows_mode` zwraca prawdę dla pustej listy. Wejście w zawody nie wymaga zmiany: emisja jest podmieniana tylko wtedy, gdy nie jest dozwolona. Oznaczenia emisji w sekcji `cabrillo` to osobne pole i zostają bez zmian.

### D5. Wiersze

Trzeci wiersz: częstotliwość, emisja i szybkość CW. Czwarty: Run, S&P i Zapisz. Piąty: F1–F8. Szybkość CW zostaje przy parametrach nadawania.

### D6. Bez nowych wpisów w Dzienniku

Wybór emisji to zwykły wpis w formularzu, tak jak dotychczas. Odmowa zapisu bez częstotliwości ma wpis ERROR z istniejącej ścieżki `core.error`. Polecenie zmiany emisji nie ma wpisu, tak jak przestrojenie.

### D7. Emisja radia

Nowe polecenie `RigCommand::Mode(String)` ustawia samą emisję w obu rodzajach połączenia. `Tune` z ostatnią znaną częstotliwością cofałoby gałkę kręconą w chwili wyboru.

Nazwę emisji daje istniejące `hamlib_mode_for_log`, z częstotliwością z `rig_state`, bo to radio ma dostać właściwą wstęgę. Polecenie jest pomijane, gdy emisja radia jest już tą samą nazwą Hamlib albo spełnia wybraną emisję według `mode_matches`. Dzięki temu ponowny wybór SSB nie zmienia wstęgi ustawionej przez operatora.

Po zmianie `follow_rig` wpisze do New QSO wstęgę, np. LSB. Zawody SSB ją przyjmują, a filtr zostaje na SSB. Odczyt sprzed zmiany nie cofa wyboru, bo emisja radia się w nim nie zmieniła.

Rozważone: zostawienie SSB w New QSO po wyborze z listy. Wymagałoby wyjątku w śledzeniu radia, a log traciłby informację o wstędze.

### D8. RST po zmianie emisji

`Entry` pamięta domyślny raport, według którego wypełniono RST. `update_exchange_fields` porównuje go z domyślnym raportem bieżącej emisji. Gdy się różnią, zamienia pola równe poprzedniej wartości domyślnej i zapamiętuje nową. Jedno miejsce obejmuje zmianę z listy i z radia. Wybór spotu czyści raporty, a wypełnia je `default_reports`, jak dotychczas.

Rozważone: zamiana tylko przy wyborze z listy. Zmiana emisji na radiu zostawiałaby wtedy błędny raport.

## Risks / Trade-offs

- [Bez radia trzeba podać częstotliwość; samo pasmo już nie wystarczy] → Wystarczy przybliżona, np. 14000, i zostaje ona na kolejne QSO. Opisane w README.
- [Przy emisjach cyfrowych radio dostaje PKTUSB, a część operatorów pracuje inaczej, np. PSK w USB] → Ta sama zasada działa już przy kliknięciu spotu; emisję można potem zmienić na radiu, a New QSO jej nie straci, dopóki radio nie zgłosi emisji spoza cyfrowych.
- [Raport 599 wpisany ręcznie w CW wygląda jak domyślny i zmieni się na 59] → W fonii 599 i tak byłoby błędne.
- [Listy nie da się obsłużyć klawiaturą, bo lista wyboru iced nie przyjmuje fokusu] → Emisja zostaje między łącznościami, a pole emisji i dziś jest poza cyklem Tab w układzie Contest.
- [Zawody bez emisji i wszystkie emisje odznaczone w Ustawieniach dają pustą listę] → Emisję nadal ustawia radio albo spot; operator może zaznaczyć emisje na karcie.
- [Emisja PSK zapisuje QSO jako PSK, a nie np. PSK63] → Zgodne z definicją zawodów; dokładny podtryb można poprawić w Edycji QSO.
- [`widen-contest-shortcuts` zmienia te same miejsca w `app.rs` i README] → Wymagania się nie pokrywają, kolejność jest dowolna.
