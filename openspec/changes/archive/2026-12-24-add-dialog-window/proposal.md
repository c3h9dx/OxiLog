# Propozycja: osobne okno na dialogi w trybie wielookienkowym

## Why

W trybie wielookienkowym okna dialogowe spoza Ustawień i Edycji QSO są rysowane wewnątrz okna głównego New QSO, które domyślnie ma 880 × 230 px. Wyższe okno dialogowe jest ucinane bez przewijania: przy imporcie ADIF nie widać przycisku „Importuj”. Specyfikacja mówi zresztą, że w tym trybie każde okno programu jest osobnym oknem systemowym.

## What Changes

- **Osobne okno:** w trybie wielookienkowym okna dialogowe okna głównego (Operator, wybór zawodów, informacje o logu, importy, eksporty, raport, problematyczne wpisy, udostępnianie logu i logi w sieci) pokazują się w jednym wspólnym oknie systemowym o rozmiarze dopasowanym do treści.
- **Blokada New QSO:** New QSO pozostaje przyciemnione i zablokowane, dopóki okno dialogowe jest otwarte, teraz także dla klawiatury. Kliknięcie w nie przenosi okno dialogowe na wierzch.
- **Pasek tytułu:** tytuł okna dialogowego jest w pasku tytułu. Przycisk zamknięcia działa jak „×”, minimalizowanie jest wyłączone, a rozmiar można zmieniać tylko w oknie „Problematyczne wpisy”.
- **Kilka okien dialogowych:** okno pokazuje najwyższe z nich, a po jego zamknięciu wraca poprzednie.
- **Raport:** nadal nie odbiera klawiatury innemu programowi; okno dialogowe pokazuje się po powrocie do OxiLoga.
- **Tryb jednookienkowy:** okna dialogowe zostają w oknie głównym, ale za wysokie dają się przewijać.

Poza zakresem: logowanie przy otwartym oknie dialogowym, zapamiętywanie położenia okna dialogowego, okna dialogowe wewnątrz Ustawień i domyślny rozmiar New QSO.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `workspace-windows`: okno systemowe dla okien dialogowych, blokada New QSO, uaktywnianie okna dialogowego zamiast okna głównego, przewijanie w trybie jednookienkowym.
- `operator-session`: okno Operator w osobnym oknie: klawiatura, kursor i próba zamknięcia.

## Impact

- **Program** (`crates/app`): widok główny i widok okna dialogowego w `ui.rs`, otwieranie okna, fokus i klawisze w `app.rs`, wysokości zależne od okna w `cabrillo_view.rs` i `ui.rs`, `README.md`.
- **Rdzeń, baza, plik ustawień i zależności:** bez zmian. Zmienia się tylko miejsce okien dialogowych, więc nie ma nowych wpisów w Dzienniku.
- **Kolejność:** po zakończeniu `add-import-problems-window`, które dodaje okno „Problematyczne wpisy”. `keep-main-window-size` zmienia te same pliki, ale tylko tryb jednookienkowy.
