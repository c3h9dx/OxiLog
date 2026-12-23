# Proposal

## Why

Przyciski F1–F8 w New QSO w trybie Contest są zawsze aktywne, także przy emisji innej niż CW i bez treści komunikatu. Kliknięcie kończy się wtedy tylko komunikatem o błędzie. Żeby uzupełnić albo poprawić makro, operator musi sam otworzyć Ustawienia i znaleźć właściwy wiersz.

## What Changes

- Przy emisji innej niż CW przyciski F1–F8 są nieaktywne.
- Przycisk bez treści komunikatu w bieżącym zestawie (Run albo S&P) jest nieaktywny także przy CW.
- Kliknięcie przycisku F1–F8 prawym przyciskiem myszy, z treścią i bez, otwiera Ustawienia na karcie Komunikaty, z kursorem w polu treści tego komunikatu.

Poza zakresem: klawisze F1–F8 i Enter, które nadal pokazują przyczynę, gdy komunikat nie został nadany; przyciski przy braku połączenia z radiem.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `qso-entry`: stan przycisków makr CW i przejście do definicji makra.

## Impact

- **Program** (`crates/app/src/ui.rs`, `app.rs`): przyciski w New QSO, karta Komunikaty, otwieranie Ustawień.
- **README:** opis przycisków i karty Komunikaty.
- **Rdzeń, format ustawień, teksty interfejsu i zależności:** bez zmian.
