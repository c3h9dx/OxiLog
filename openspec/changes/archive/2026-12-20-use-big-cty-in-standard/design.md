# Projekt techniczny obsługi CTY i Big CTY

## Context

`crates/app/src/cty.rs` używa dziś jednego `online::Dataset<String>` dla CTY, zapisuje `cache/cty.json` i buduje `CtyList`. Pole `App.cty` zasila New QSO, okno DXCC, Mapę, oznaczenia spotów, WSJT-X, Dyplomy, ręczne uzupełnianie DXCC i funkcje zawodów. Zmiany `WorkMode` pochodzą z poleceń użytkownika oraz asynchronicznego otwierania i zamykania sesji zawodów w `contest_app.rs`. `applog` ma już wspólną ścieżkę dla okna Dziennik i stderr.

Kanał Big CTY odsyła do strony wydania. Sprawdzone archiwum z 30 listopada 2026 r. zawiera `cty.csv`, `cty.dat`, informacje o wydaniu i licencję. CSV ma identyczną strukturę kolumn jak zwykły CTY, więc oba warianty mogą użyć `CtyList::parse`. [Kanał wydań Big CTY](https://www.country-files.com/category/big-cty/feed/), [Sprawdzone archiwum Big CTY](https://www.country-files.com/bigcty/download/2026/bigcty-20261130.zip)

## Goals / Non-Goals

**Goals**

- Każde rozpoznanie używa tej samej definicji aktywnego trybu albo jawnie korzysta z CTY, gdy dotyczy klasyfikacji zawodów.
- Aktualizacja jednego źródła i przełączenie trybu działają bez pobierania w ścieżce obsługi klawiatury.
- Pomiar porównuje koszt wyszukiwania po wczytaniu dwóch rzeczywistych list w tej samej wersji HLog.

**Non-Goals**

- Dodawanie ręcznego selektora źródła, zmiana zasad mnożników i przepisywanie wcześniej zapisanego DXCC.
- Przebudowa reguł dopasowania wyjątków i znaków łamanych.

## Decisions

### Dystrybucja i pamięć podręczna

Utrzymać dotychczasowe pobieranie CTY z `https://www.country-files.com/cty/cty.csv` oraz istniejący `cache/cty.json`. Dla Big CTY odczytać najnowszy poprawny wpis z kanału RSS `/category/big-cty/feed/`, odczytać ze strony wydania odsyłacz do oficjalnego archiwum i wypakować tylko główny `cty.csv`. Walidować adresy HTTPS do Country Files i format odsyłacza archiwum. Użyć limitów rozmiaru odpowiedzi i odczytu ZIP, aby uszkodzone archiwum nie blokowało pracy. Walidować CSV tym samym parserem co CTY i zapisać treść razem z datą pobrania oraz identyfikatorem wydania w oddzielnym `cache/big-cty.json`. Podtrzymywać ostatnią poprawną kopię danego źródła przy błędach.

Użyć istniejącej pętli `online` i jej niezależnych harmonogramów 7 dni oraz ponawiania. Wykorzystać wstrzykiwany mechanizm pobierania do obsługi wieloetapowego pobrania Big CTY. Rozpoznanie osobnego wydania z kanału pozwala aktualizować dane bez przypinania daty wydania w aplikacji. Pobieranie i odczyt archiwum odbywają się w tle. Kiedy pobieranie jest wyłączone, korzystać wyłącznie z poprawnej lokalnej kopii odpowiedniego typu. Wybór źródła wynika z trybu także wtedy, gdy lista jest niedostępna.

### Wybór listy i cykl życia

W aplikacji utrzymywać osobne kopie w pamięci, z rodzajem źródła i niezmiennym `Arc<CtyList>`. Typ źródła wyznaczać z aktualnego `settings.work_mode`. Wspólny odczyt aktywnej listy zasila podgląd, zapis New QSO, Mapę, oznaczenia spotów, Dyplomy, dobieranie DXCC dla WSJT-X i polecenie przeliczenia brakujących danych. Tam, gdzie operacja trwa w tle, przekazać kopię uchwytu z chwili rozpoczęcia. Import ADIF, który przyjmuje dane zapisane w pliku, zachowuje te dane. Funkcje modelu zawodów powinny mieć jawny dostęp do CTY także w przejściowych stanach otwierania sesji. Dzięki temu spóźniona odpowiedź z pobrania Big CTY może zaktualizować swój cache bez wpływu na mnożniki Contest.

W cyklu aktualizacji porównać aktywny typ źródła po rozstrzygnięciu zmiany trybu w `update_contest`, a przed odświeżeniem oznaczeń spotów. Aktualizację aktywnej listy i zmianę źródła uwzględnić też we wszystkich buforach zależnych od bieżącego rozpoznania, np. oznaczeń i podpowiedzi. Nie tworzyć osobnej kopii wyboru z ustawień zmienianej tylko przez menu, ponieważ przywracanie sesji i błędy profilu również przełączają tryb. Zapisaną wcześniej klasyfikację QSO nadal odczytywać z logu.

### Okno i Dziennik

W oknie DXCC umieścić nazwę listy nad informacją o wyniku. Stan niedostępności pokazywać przy tej nazwie, niezależnie od wpisanego znaku. Jeżeli wcześniej wdrożono `explain-dxcc-callsign-matches`, zachować jej opis trafienia pełnego znaku lub prefiksu w tym samym widoku. Etykieta listy i wynik korzystają z jednego odczytu stanu.

Wpis INFO wysyłać przez `applog` wyłącznie po zmianie typu źródła, z poprzednią nazwą, nową nazwą, trybem i stanem dostępności. Początkowa inicjalizacja ma ustawić punkt odniesienia do porównań. Odświeżenie danych tego samego typu oraz układ jedno- lub wielookienkowy nie zmieniają typu źródła.

### Benchmark

Rozszerzyć istniejący pomiar w `crates/core/src/dxcc.rs` albo dodać obok niego test `porownanie_cty_big_cty` uruchamiany jawnie w `--release`. Użyć lokalnych przypiętych plików CTY i Big CTY z identyfikatorami wydań i notą licencyjną. Zestaw znaków powinien zawierać trafienia po prefiksie, kilka wyjątków różniących listy, znaki łamane oraz brak dopasowania. Zastosować rozgrzewkę i kilka naprzemiennych serii po 100 000 wyszukiwań na źródło, odczytując wyniki tak, aby kompilator nie usunął pracy. Poza mierzoną pętlą wczytać pliki i zbudować indeksy. Raportować medianę czasu całej serii, czas na znak i liczbę trafień dla obu list. Zachować obecne kryterium wydajności okna DXCC. Relacja czasów obu list ma być wynikiem pomiaru, bez wymogu konkretnego stosunku.

## Risks / Trade-offs

- [Zmiana schematu kanału albo archiwum] → Zachować ostatnią poprawną kopię Big CTY i ponowić pobranie zgodnie z harmonogramem.
- [Aktualizacja źródła nieaktywnego podczas pracy] → Zapisać ją w odpowiednim miejscu, a przeliczać bieżące rozpoznania tylko wtedy, gdy korzystają z tego źródła.
- [Pierwszy start Standard bez kopii Big CTY i bez sieci] → Wskazać niedostępność Big CTY, zachowując możliwość zapisu QSO. Dotychczasowa kopia CTY jest dostępna w Contest.

## Migration Plan

Istniejąca kopia `cty.json` zachowuje nazwę i format. Kopia Big CTY powstaje po pierwszym poprawnym pobraniu. Schemat logu i format wcześniejszych QSO pozostają zgodne. Dokument użytkownika wyjaśni dostępność offline po aktualizacji aplikacji.
