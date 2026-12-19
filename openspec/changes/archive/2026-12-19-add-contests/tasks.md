# Tasks

## 1. Przygotowanie

- [x] 1.1 Sprawdzenie zależności: `add-dxcc` i `add-entry-layouts` wdrożone. Poprawki w ich kodzie i artefaktach:
  - `Settings.entry_layout` → `Settings.work_mode` (D3);
  - pole „odebrana wymiana” jako pola z definicji (D6).
  Zasada nazw kolumn ADIF dopisana do `openspec/config.yaml` (context). Weryfikacja: `openspec validate --all --strict` bez błędów; test odczytu starego `settings.ron` z `entry_layout` (tryb wynika z układu).

## 2. Definicje zawodów (rdzeń, D1, D2)

- [x] 2.1 Moduł `hlog_core::contest`: model definicji, odczyt RON, walidacja pól (`check`), wybór wariantu wymiany po kraju (`when`), alternatywne wartości wymiany IARU i wskazanie zbioru podmiotów CQ WW. Pliki `contests/*.ron` w repozytorium (SP DX, CQ WW CW/SSB, ARRL DX CW/SSB, IARU HF) zgodne z aktualnymi regulaminami: listy województw, stanów, prowincji i centrali sprawdzone w źródłach i podane w opisie przeglądu. Kod nie zawiera definicji. Weryfikacja: testy:
  - wszystkie pliki z repozytorium czytają się bez błędów (scenariusz „Skopiowane definicje”);
  - scenariusz „Wymiana zależna od kraju”;
  - plik z błędem daje opis z nazwą pliku;
  - `Range` i `OneOf` odrzucają złe wartości.
  - IARU HF przyjmuje strefę, skrót HQ lub kod funkcyjny bez zgadywania postaci na podstawie kraju.
- [x] 2.2 Odczyt katalogu `cache/contests` (ścieżka wspólna z usługą `online`), tylko do odczytu, ponowny odczyt przy otwarciu okna wyboru zawodów, lista błędów (D2). Weryfikacja: testy na katalogu tymczasowym: scenariusze „Własne zawody”, „Usunięty plik” (katalog bez zmian po starcie), „Błąd w pliku definicji”, „Brak definicji”.

## 3. Baza i logika zawodów (D4, D5)

- [x] 3.1 Migracja z `stx`, `srx`, `state`, `contest_id` i indeksem `(profile_id, call)`; pola wymiany w `NewQso`, `QsoEdit`, `Qso`, `QsoRow`; `docs/schema.md`. Weryfikacja:
  - testy migracji starego logu i schematu;
  - testy scenariuszy „CQ WW” i „Numer łączności” (złożenie rekordu z pól wymiany);
  - testy scenariuszy „Poprawka numeru odebranego” i „Numer niebędący liczbą”.
- [x] 3.2 Następny numer i `ContestState` (duplikaty, mnożniki, znane wartości stacji). Weryfikacja:
  - testy scenariuszy „Kolejne numery”, „Usunięta ostatnia łączność”, „Nowa strefa na paśmie”;
  - testy wszystkich reguł duplikatu i mnożników raz w zawodach i na paśmie;
  - SP DX z obu stron;
  - IARU HF zalicza wyłącznie mnożnik odpowiadający odebranej wymianie, raz na paśmie.
  - CQ WW rozróżnia bazowy podmiot DXCC i wpis WAE oraz klasyfikuje IG9/IH9, zachowując zgodność ocen zapisanych QSO i spotów.
  - pomiar budowy stanu dla profilu 10 000 QSO (wynik w opisie przeglądu).

- [x] 3.3 Identyfikator zawodów jako pole Profilu QSO. Utworzenie profilu w oknie zawodów ustawia identyfikator z definicji. Weryfikacja: migracja z wersji 6, dziedziczenie i nadpisanie, edycja profilu, przywrócenie danych oraz usunięcie profilu z zachowaniem QSO.

## 4. Interfejs (D3, D6)

- [x] 4.1 Tryb pracy w menu i okno „Zawody” (lista, błędy plików, wybór albo utworzenie profilu), zapamiętanie w `Settings.contest_sessions`, przywrócenie profilu przy wyjściu; nazwa zawodów w pasku stanu; tłumaczenia pl i en. Weryfikacja:
  - testy stanu scenariuszy „Wejście w zawody”, „Powrót do trybu Standard”, „Anulowanie wyboru”, „Tryb po ponownym uruchomieniu”;
  - ręcznie na paczce `HLog.app` w izolowanym katalogu domowym scenariusz „Kontynuacja zawodów”.
- [x] 4.2 New QSO w trybie Contest: pola odbierane z definicji, numer, podpowiedź strefy, walidacja przy zapisie, informacja o mnożniku, makra `{EXCH}` i `{NR}`; Edycja QSO z polami zawodów. Weryfikacja:
  - testy stanu scenariuszy „Pola CQ WW”, „Brak wymiany” i „Wymiana IARU HF zamiast podpowiedzi strefy”;
  - przyciski F1–F8 bezpośrednio pod kontrolkami New QSO, z etykietami aktywnego zestawu. Test potwierdza wysłanie treści Run i S&P z rozwiniętymi makrami oraz brak zapisu QSO po kliknięciu;
  - ręcznie seria 20 QSO w CQ WW i SP DX (obie strony) tylko klawiaturą.
- [x] 4.3 Last QSO i Log w trybie Contest: filtr po profilu, kolumny zawodów, przywrócenie filtrów i kolumn po wyjściu. Weryfikacja: testy stanu scenariuszy „QSO spoza zawodów” i „Filtr po wejściu w zawody”; przywrócenie filtrów; ręcznie w obu trybach okien.
- [x] 4.4 Oznaczenia Clustera i Band Mapy w trybie Contest (`spot_mark`) w miejsce oznaczeń DXCC; odświeżanie po zapisie, edycji i usunięciu QSO profilu. Weryfikacja:
  - testy funkcji scenariuszy „Nowa stacja bez mnożnika”, „Nowy mnożnik”, „Duplikat”, „Mnożnik z wcześniejszej wymiany”, „Nieznana wartość mnożnika”, „Klasyfikacja CQ WW w spocie”, „Nieznana wymiana IARU HF”;
  - ręcznie na udawanym serwerze clustera w jasnym i ciemnym motywie.

- [x] 4.5 Usunięcie pojedynczego QSO z potwierdzeniem w jego edycji. Testy integracyjne obejmują anulowanie, usunięcie bez naruszenia innego QSO, ponowne użycie ostatniego numeru SP DX i odświeżenie oznaczenia mnożnika.

## 5. Sprawdzenie całości

- [x] 5.1 README: tryb Contest, katalog definicji i polecenia kopiowania plików z `contests/` dla macOS, Windows i Linuksa, format pliku z przykładem, pola w bazie. Sprawdzenie na paczce `HLog.app` w izolowanym katalogu domowym: start bez definicji (scenariusz „Brak definicji”), ręczne skopiowanie plików, praca w CQ WW. Eksport ADIF (jeśli `add-adif-exchange` wdrożona) zawiera `STX`, `SRX`, `STX_STRING`, `SRX_STRING`, `CQZ`, `STATE`, `CONTEST_ID`. Weryfikacja: wyniki w opisie przeglądu; `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` bez błędów.

## Stan weryfikacji

- Użytkownik potwierdził ręczne logowanie, numerację oraz pomyślną weryfikację wszystkich scenariuszy z zadań 4.1–4.4 i 5.1.
- Wersja release zbudowała stan 10 000 QSO w 8,53 ms w pomiarze testowym.
- Test integracyjny aplikacji sprawdza anulowanie wyboru, utworzenie i aktywację profilu, odrzucenie niewłaściwej strefy, zapis wymiany CQ WW, odświeżenie oznaczenia mnożnika, przywrócenie poprzedniego profilu i wznowienie sesji.
- Testy automatyczne aplikacji sprawdzają także zapis po 20 QSO SP DX dla stacji polskiej i zagranicznej, wymianę HQ w IARU HF, filtrowanie Logu i Last QSO w stanie obu trybów okien oraz przeliczenie mnożnika po edycji i usunięciu QSO.
- Eksport ADIF z zapisanej łączności zawiera `STX`, `SRX`, `STX_STRING`, `SRX_STRING`, `CQZ`, `STATE` i odziedziczony `CONTEST_ID`.
- `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` zakończyły się powodzeniem. Zbudowano paczkę macOS `target/release/HLog.app`.
- `openspec validate --all --strict` zakończyło się pomyślnie dla wszystkich 29 pozycji. Test wczytania starego pola `entry_layout` również przeszedł.

## Workflow follow-up

- Pobieranie definicji z internetu w cotygodniowej synchronizacji (usługa `online`) i ręczne wymuszenie synchronizacji: osobna zmiana, gdy powstanie serwer z definicjami.

- `add-adif-exchange` (D2, tabela pól) dopisuje `STX`, `SRX`, `STATE`, `CONTEST_ID`: zrobić w zmianie wdrażanej jako druga.
- `add-entry-layouts`: przełącznik układu staje się przełącznikiem trybu pracy (zadanie 1.1).
