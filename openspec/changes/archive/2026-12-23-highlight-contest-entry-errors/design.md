# Design

## Context

Motywacja: proposal.md, „Why”. Opis zakłada wdrożone `improve-contest-entry-mode`. Stan, który wyznacza rozwiązanie:

- `App::submit_qso` (`crates/app/src/app.rs`) kończy na pierwszym błędzie i zna tylko jego tekst. Reguły są w `parse_khz`, `Definition::allows`, `contest_entry::split` i `to_record`.
- `Definition::allows` zwraca jeden wynik dla pasma, emisji i kraju. Osobno dostępne jest tylko `allows_mode`.
- Po `improve-contest-entry-mode` układ Contest nie ma pola pasma: pasmo wynika z częstotliwości, a jej brak zatrzymuje zapis w `submit_qso`. Emisja jest listą wyboru i może pokazywać wartość spoza listy, ustawioną przez radio albo spot.
- Brak znaku albo emisji wykrywa dopiero rdzeń (`validate_qso`), a odpowiedź przychodzi później.
- `contest_enter` traktuje wymianę bez składnika jako jeszcze nieodebraną: ponawia komunikat i nie dochodzi do zapisu.
- Pole tekstowe iced 0.14 nie zgłasza utraty fokusu. Jest za to `contest_entry::focused_id()`, które odczytuje pole z fokusem i służy dziś obsłudze Tab. Pole częstotliwości nie ma identyfikatora, a lista wyboru nie przyjmuje fokusu.
- Subskrypcja zdarzeń przepuszcza klawisze i zdarzenia okien, bez myszy.
- `Entry::clear_contact` tworzy formularz od nowa po zapisie, po Esc i po wybraniu spotu.

## Goals / Non-Goals

**Goals:**

- Błąd pola liczony z bieżących wartości, tymi samymi regułami co zapis.
- Wyjście z pola wykrywane bez własnego widżetu.

**Non-Goals:**

- Ogólny mechanizm walidacji formularzy dla innych okien.
- Zmiana komunikatów i kolejności sprawdzania w `submit_qso`.

## Decisions

### D1. Ramka to „pole sprawdzone” i „pole błędne”

`Entry` pamięta zbiór pól sprawdzonych (`checked`), a nie błędów. Widok pokazuje ramkę, gdy pole jest w zbiorze i funkcja błędu zwraca dla niego prawdę w tej chwili.

- Próba zapisu dodaje do zbioru wszystkie pola.
- Wyjście z wypełnionego pola dodaje to pole. Nie dotyczy listy emisji: wybór z niej jest zawsze dozwolony, a emisję z radia i spotu sprawdza próba zapisu.
- Zmiana treści albo wybór z listy przez operatora usuwa pole ze zbioru.
- `clear_contact` zeruje zbiór razem z resztą formularza. Zmiana i zakończenie zawodów zerują go jawnie, bo nie czyszczą formularza.

Dzięki temu wartość poprawiona przez radio sama traci ramkę i nie trzeba pilnować odświeżania błędów.

Rozważone: zapamiętanie listy błędów z ostatniego sprawdzenia. Lista dezaktualizowałaby się po zmianie z radia, z podpowiedzi albo z listy krajów.

### D2. Błąd pola

Jedna funkcja w `contest_app.rs` odpowiada, czy pole ma błąd:

| Pole | Błąd |
| --- | --- |
| Znak | pusty albo kraj niezgodny z zawodami |
| RST nadany, odebrany | zawody mają RST w tym kierunku, a wartość nie przechodzi reguły składnika |
| Grupa nadawana, odebrana | `split` zwraca błąd; przy pustym znaku w zawodach z wymianą zależną od kraju grupa odebrana ma błąd tylko wtedy, gdy jest pusta |
| Częstotliwość | pusta, `parse_khz` zwraca błąd albo pasmo z niej wynikające jest poza pasmami zawodów |
| Emisja | pusta albo spoza emisji zawodów |

RST i grupa są sprawdzane osobno, więc błąd grupy nie zasłania błędu RST. Bez listy krajów kraj jest nieznany i nie daje błędu, tak jak przy zapisie.

W rdzeniu z `allows` wychodzą dwie metody, `allows_band` i `allows_opponent`, a `allows` składa się z nich i z `allows_mode`. Test sprawdza, że formularz bez błędu pola przechodzi `submit_qso`, a każdy błąd z tabeli zatrzymuje zapis.

Rozważone: przerobienie `submit_qso`, żeby zbierał błędy z polami. Zmieniłoby to ścieżkę wspólną z układem Standard, a wyjście z pola i tak potrzebuje sprawdzenia bez zapisu.

### D3. Wyjście z pola

`Entry` pamięta pole ostatnio zmienione przez operatora (`editing`). Pole jest opuszczone, gdy:

- operator zmienia inne pole,
- spacja w znaku albo w RST odebranym przenosi fokus,
- Enter przenosi kursor do odebranej wymiany,
- odczyt fokusu po Tab, Shift+Tab albo naciśnięciu przycisku myszy wskazuje inne pole lub brak pola.

Odczyt fokusu to `focused_id()` wysłane po zmianie fokusu; wynik wraca osobnym komunikatem. Częstotliwość dostaje identyfikator, bo bez niego kliknięcie we własne pole wyglądałoby jak wyjście. Nie wchodzi do cyklu Tab. Otwarcie listy emisji zabiera fokus polu tekstowemu, więc jest zwykłym wyjściem z niego.

Naciśnięcia myszy przychodzą z osobnej subskrypcji, czynnej tylko przy aktywnych zawodach. Liczą się także zdarzenia przechwycone przez widżet, ale tylko z okna z formularzem.

Śledzone jest pole zmienione, a nie każde z fokusem. Dzięki temu programowe ustawienia fokusu nie wymagają obsługi, a przejście Tabem przez podpowiedź niczego nie oznacza.

Rozważone: własny widżet zgłaszający utratę fokusu (dużo kodu dla sześciu pól tekstowych) i sprawdzanie po czasie bez pisania (ramka pojawiałaby się w trakcie odbioru wolno nadawanej grupy).

### D4. Enter przy niepełnej wymianie

Gdy `contest_enter` wybiera przejście do wymiany, a tekst grupy odebranej nie jest pusty, do zbioru trafiają RST odebrany i grupa odebrana. Funkcja błędu wskaże właściwe z nich. Bez tego operator z wpisem „MA” zamiast „MA 015” słyszałby tylko ponowione komunikaty.

### D5. Wygląd

`style::field_error` to `style::field` z ramką 2 px w kolorze `danger` bieżącego wyglądu, taką samą w każdym stanie pola. Fokus widać po kursorze tekstowym. Lista emisji ma odpowiednik `style::pick_error` na bazie `style::pick`. Ramka iced jest rysowana wewnątrz pola, więc jej grubość nie przesuwa układu, a pomaga osobom słabo rozróżniającym kolory.

### D6. Dziennik

Nieudana próba zapisu ma już wpis ERROR z treścią z paska stanu i to się nie zmienia. Samo oznaczenie pola nie jest wpisywane: w zawodach byłyby to setki wpisów o literówkach poprawionych przed zapisem.

## Risks / Trade-offs

- [Funkcja błędu i `submit_qso` mogą się rozejść przy przyszłej zmianie reguł] → Obie korzystają z tych samych funkcji, a test z D2 porównuje ich wyniki.
- [W trybie wielookienkowym kliknięcie w inne okno programu nie jest wyjściem z pola] → Pole zachowuje wtedy fokus, a błąd i tak pokaże próba zapisu.
- [Ramka mówi, gdzie jest błąd, ale po wyjściu z pola nie mówi jaki] → Przyczynę podaje pasek stanu przy próbie zapisu, jak dotychczas.
- [Zmiana dotyka tych samych miejsc w `app.rs` i `state.rs` co `improve-contest-entry-mode` i `widen-contest-shortcuts`] → Pierwsza z nich wchodzi wcześniej, z drugą wymagania się nie pokrywają. Skok po Band Mapie i przejście na Run czyszczą formularz przez `clear_contact`, więc usuwają też ramki.
