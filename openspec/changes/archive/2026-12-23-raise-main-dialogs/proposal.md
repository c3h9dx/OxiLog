# Proposal

## Why

W trybie wielookienkowym okna dialogowe spoza Ustawień są rysowane w oknie głównym, razem z New QSO. Gdy operator wywoła je z innego okna, np. zmianę operatora skrótem Ctrl/Cmd+O z okna Log, okno główne nie wychodzi na wierzch i nie dostaje klawiatury. Okna dialogowego często nie widać i nie da się w nim nic wpisać, a dopóki jest otwarte, nie działają skróty zawodów; przy wyborze operatora nie da się też zapisać QSO.

## What Changes

- W trybie wielookienkowym otwarcie okna dialogowego w oknie głównym przenosi okno główne na wierzch, także zminimalizowane, i daje mu klawiaturę. Dotyczy to okien: Operator, wybór zawodów, informacje o logu, import potwierdzeń, import i eksport ADIF, eksport SOTA CSV, eksport Cabrillo oraz raporty.
- Ponowne wywołanie polecenia, którego okno dialogowe jest już otwarte, znowu przenosi je na wierzch, bez zmiany tego, co jest w nim wpisane. Ponowne Ctrl/Cmd+L przestaje przy tym kasować wybór zawodów.
- Raport z importu, pobrania albo wysyłki, który pojawia się, gdy aktywny jest inny program, nie odbiera mu klawiatury. Okno główne wychodzi na wierzch po powrocie do OxiLoga.
- Okno Operator po otwarciu ma kursor w polu nowego operatora.

Poza zakresem: powrót do poprzedniego okna po zamknięciu okna dialogowego, przeniesienie okien dialogowych do osobnych okien systemowych, okna dialogowe Ustawień (są w swoim oknie) i kursor w polach pozostałych okien dialogowych.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `workspace-windows`: okna dialogowe okna głównego wychodzą na wierzch w trybie wielookienkowym.
- `operator-session`: kursor w polu nowego operatora po otwarciu okna Operator.

## Impact

- **Program** (`crates/app/src/app.rs`, `contest_app.rs`): wykrywanie otwarcia okna dialogowego, polecenia menu, śledzenie aktywnego okna na wszystkich systemach.
- **Rdzeń, baza, ustawienia, teksty interfejsu, README i zależności:** bez zmian.
- **Kolejność:** `improve-contest-entry-mode` zmienia te same pliki; tę zmianę wdraża się po zakończeniu tamtej.
