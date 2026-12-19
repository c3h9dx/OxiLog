# Zadania

## 1. Definicje i punktacja

- [x] 1.1 Dodać opcjonalną konfigurację punktacji w RON oraz ocenę reguł w rdzeniu. Testy obejmują starszy plik, błędną regułę, kolejność dopasowania, prawidłowe zero punktów i brak danych. Opisać sekcję punktacji z przykładem w `contests/README.md`.
- [x] 1.2 Uzupełnić sześć dostarczonych definicji i powiązać je z regulaminami wskazanymi w projekcie. Testy na przykładowych logach weryfikują punkty, mnożniki i ich iloczyn dla każdej rodziny zawodów, z rozróżnieniem obu stron SP DX i ARRL DX, przypadków geograficznych CQ WW oraz wymiany liczbowej, HQ i funkcyjnej w IARU HF. Test odczytu obejmuje wszystkie sześć plików.

## 2. Dane podsumowania i sesja

- [x] 2.1 Odczytać efektywne dane QSO i wyliczać podsumowanie z podziałem na pasma oraz mnożniki wspólne. Testy obejmują filtrowanie po profilu i identyfikatorze, dziedziczenie i nadpisanie, kolejność QSO, duplikaty oraz brak wymaganych danych.
- [x] 2.2 Podłączyć podsumowanie do cyklu sesji. Test integracyjny sprawdza aktualizację po zapisie, edycji i usunięciu QSO, odtworzenie po wznowieniu sesji oraz zmianę sesji w trakcie odczytu.

## 3. Okno Contest

- [x] 3.1 Dodać okno, pozycję w menu i tłumaczenia PL/EN. Sprawdzić podsumowanie, listę mnożników, brak aktywnych zawodów i niedostępną lub niepełną punktację. Ręcznie sprawdzić otwarcie, zamknięcie i odtworzenie układu w obu trybach okien oraz bieżącą aktualizację podczas logowania.
