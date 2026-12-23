# Zadania

## 1. Rekordy i tekst w rdzeniu

- [x] 1.1 Dodać `adif::Problem` i `write_problems` z czyszczeniem komentarza (D1). Weryfikacja: testy „Ponowny odczyt” i „Znak specjalny w danych”, także z nową linią w komentarzu i polskimi znakami w wartości.
- [x] 1.2 Dodać rekord do `unmatched` w imporcie potwierdzeń (D2). Weryfikacja: testy `qsl.rs` i `tests/dxcc.rs` sprawdzają numer, opis i pola rekordu bez pasującego QSO oraz brak rekordu LoTW z `QSL_RCVD` N.
- [x] 1.3 Dodać rekord ze slave do `DoubleLogged` i `Mismatch` (D3). Weryfikacja: testy „Różnica z profilu”, „Podwójnie zalogowane QSO” i „Rekord jak w eksporcie” z porównaniem do `export_adif`; istniejące testy synchronizacji przechodzą.

## 2. Podsumowania i okno

- [x] 2.1 Zamienić listy wpisów w trzech raportach na liczby i `Vec<Problem>` z komentarzami pl/en (D2, D4). Weryfikacja: testy „Liczby bez listy wpisów”, „Rekord odrzucony”, „Duplikat QSO z logu”, „Duplikat w pliku”, „Odrzucony rekord za duplikatami”, „Import mieszany”, „Rekord bez pasującego QSO” i „Komentarz i rekord”, w obu językach.
- [x] 2.2 Dodać przycisk „Pokaż problematyczne (N)” i okno z polem tylko do odczytu (D5, D6). Weryfikacja: testy „Otwarcie okna”, „Import bez problemów”, „Powrót do podsumowania”, „Próba zmiany tekstu”, „Duża liczba duplikatów”, „Pobranie z serwisu” oraz raportu, który przychodzi przy otwartym oknie.
- [x] 2.3 Dodać „Kopiuj” i „Zapisz .adi…” (D7). Weryfikacja: testy „Zapis do pliku”, „Nieudany zapis” i „Kopiowanie” z treścią i poziomem wpisów Dziennika oraz rezygnacji bez wpisu; pomiar w wersji release: otwarcie okna z 500 wpisami po ok. 1 kB poniżej 0,5 s i płynne przewijanie.
- [x] 2.4 Opisać okno w `README.md` w częściach o imporcie ADIF, potwierdzeniach i synchronizacji, z poprawianiem i ponownym importem oraz radą o niezgodnych QSO. Weryfikacja: opis nie wspomina już o liście wpisów w raporcie i zgadza się ze specyfikacją.

## 3. Sprawdzenie całości

- [x] 3.1 Sprawdzić ręcznie na kopii z osobnym katalogiem danych, w obu trybach okien: import pliku z błędami i duplikatami, zapis, poprawienie i ponowny import, pobranie logu z drugiej kopii programu, import eQSL bez pasującego QSO i ponowny import 100 000 QSO. Weryfikacja: poprawione rekordy trafiają do logu, a „Kopiuj” i „Zapisz” przy 100 000 wpisów nie zawieszają programu.
- [x] 3.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-import-problems-window --strict`. Weryfikacja: wszystkie trzy przechodzą.
