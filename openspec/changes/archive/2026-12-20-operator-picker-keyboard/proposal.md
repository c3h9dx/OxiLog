# Propozycja nawigacji klawiaturą w oknie Operator

## Why

Okno Operator przyjmuje nowy znak z klawiatury, a wybór gotowej pozycji z listy wymaga użycia przycisku. Podczas zmiany operatora użytkownik ma móc wskazać znany znak i zatwierdzić go bez sięgania po mysz.

## What Changes

- W otwartym oknie Operator Cmd+↑/↓ na macOS i Ctrl+↑/↓ na Windows i Linuksie przesuwają wyróżnienie po widocznych pozycjach.
- Enter zatwierdza wyróżnioną pozycję. Wpisywanie znaku przełącza zatwierdzanie z powrotem na pole nowego znaku.
- Skróty działają w oknie otwieranym na początku sesji multi-op oraz przy zmianie operatora w trakcie sesji. Nawigacja obejmuje „brak operatora”, gdy jest dostępny.
- Jeśli lista wymaga przewijania, wyróżniona pozycja pozostaje widoczna.

## Capabilities

### New Capabilities

### Modified Capabilities

- `operator-session` — nawigacja po liście i zatwierdzanie operatora klawiaturą.

## Impact

Zmiana dotyczy obsługi zdarzeń okna głównego, stanu okna Operator i jego widoku w `crates/app`. Zatwierdzanie korzysta z istniejącej ścieżki zmiany operatora sesji.
