# Projekt: lista serwerów i wybór radia w Ustawieniach

## Context

- Karta Profile QSO (`profiles_tab`, zmiana `reorganize-settings-tabs`) ma po lewej przycisk dodawania i przewijaną listę o szerokości `PROFILE_LIST_W`, a po prawej przewijane pola z przyciskami pod nimi. Wybraną pozycję wyróżnia `style::selected_item`.
- `cluster_edit: Option<u32>` to serwer pokazany w polach; po starcie programu jest pusty. Zmiana adresu, portu albo znaku od razu wywołuje `cluster_settings_changed`.
- `rig_direct_fields` filtruje modele funkcją `filter_models` i pokazuje najwyżej 12. Hamlib zna ok. 310 modeli, a `hamlib::models()` odczytuje je raz.
- iced 0.14 ma `combo_box`: pole tekstowe z listą, sterowane też strzałkami i Enterem. Rysuje tylko widoczne wiersze.

## Goals / Non-Goals

**Goals:**

- Ten sam układ i wygląd list na kartach Profile QSO i Cluster.
- Wybór radia bez nowej zależności.

**Non-Goals:**

- Ogólny widżet „lista i szczegóły” dla innych okien.

## Decisions

### D1. Karta Cluster

- Lista ma szerokość i styl listy profili. Pozycja to nazwa i pod nią `adres:port`, oba skracane przez `Ellipsis`. Serwer bez nazwy ma w pierwszej linii `adres:port`, bez powtórzenia w drugiej. „Dodaj serwer” jest nad listą, a „Usuń serwer” pod polami.
- Karta nie korzysta ze wspólnego przewijania: lista i pola przewijają się osobno, a przyciski są zawsze widoczne.
- Wejście na kartę bez `cluster_edit` albo z numerem nieistniejącego serwera wybiera pierwszy serwer i ustawia tekst pola portu. Usuwanie wybiera sąsiedni serwer, tak jak dziś. Bez serwerów po prawej jest informacja z zachętą do dodania.

Wspólny jest styl i szerokość listy, a nie funkcja: wiersz profilu ma znacznik aktywnego i kłódkę, których serwer nie ma.

### D2. WSJT-X na karcie Ogólne

`wsjtx_settings` jest ostatnią sekcją karty Ogólne, po „Internet”, z nagłówkiem jak pozostałe. Działa bez otwartego logu i niezależnie od „Łącz się z internetem”, bo nasłuch jest lokalny.

Alternatywa: stała pozycja WSJT-X na liście karty Cluster. Byłaby wyjątkiem, którego nie można usunąć ani połączyć jak serwera.

### D3. Pole modelu radia

- `combo_box::State` powstaje z `hamlib::models()` przy pierwszym wejściu na kartę Radio z dostępną biblioteką. Pozycje mają dzisiejszy opis: producent, nazwa i numer w nawiasie.
- `combo_box` porównuje fragmenty bez wielkości liter i bez znaków innych niż litery i cyfry, więc „ic7300” i „IC-7300” dają to samo. `filter_models` dostaje tę samą zasadę i służy tylko do sprawdzenia, czy cokolwiek pasuje.
- `combo_box` przy braku wyników chowa listę bez słowa, dlatego pod polem zostaje „Brak pasujących modeli”. Zamknięcie listy bez wyboru czyści wpisany tekst, a pole wraca do wybranego modelu.
- Zapisany model, którego nie ma w bibliotece, pole pokazuje jako numer. Bez biblioteki pole jest tylko do odczytu, a karta wyjaśnia przyczynę tak jak dziś.
- Lista ma ograniczoną wysokość i przewija się. Styl pola i listy jest taki jak przy innych polach i listach wyboru.
- Esc zamyka tylko listę: pole przechwytuje ten klawisz, więc Ustawienia zostają otwarte.

Alternatywa: `pick_list` bez wyszukiwania. Przy 310 modelach szukanie wymagałoby długiego przewijania.

### D4. Osobne okno Ustawień

Treść ma po bokach i na dole 16 px marginesu, tyle co okno dialogowe. Przyciski minimalizacji i powiększania są nieaktywne (z wyjątkami niżej), ale nadal można zmieniać rozmiar okna.

Iced łączy powiększanie ze zmianą rozmiaru. Dlatego na każdym systemie okno otwiera się bez zmiany rozmiaru, a program włącza ją zaraz po otwarciu.

Wyjątki, których program nie obchodzi, żeby kod był wspólny dla wszystkich systemów:
- macOS razem ze zmianą rozmiaru włącza przycisk powiększania, więc zostaje on aktywny;
- na Linuksie mogą działać oba przyciski, bo winit 0.30 nie umie ich tam wyłączyć.

## Risks / Trade-offs

- [Kółko myszy nad otwartą listą może przewijać też kartę] → sprawdzenie ręczne w obu trybach okien.
- [Lista przy dolnej krawędzi niskiego okna ma mało miejsca] → `combo_box` otwiera ją po tej stronie pola, gdzie jest go więcej; test w niskim oknie.
- [Użytkownicy znają WSJT-X z karty Cluster] → README wskazuje nowe miejsce.
