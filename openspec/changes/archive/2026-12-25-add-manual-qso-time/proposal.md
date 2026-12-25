# Proposal

## Why

New QSO zapisuje każdą łączność z czasem chwili zapisu. Łączności zapomnianej albo przepisywanej z papieru nie da się dodać z właściwym czasem: trzeba ją zapisać, a potem poprawić w Edycji QSO, przy czym zostaje w niej pogoda kosmiczna z chwili zapisu.

## What Changes

- New QSO w układzie Standard ma przełącznik „Czas teraz”, domyślnie włączony. Zapis działa wtedy jak dotąd.
- Po wyłączeniu przełącznika operator podaje datę i czas UTC, a QSO zapisuje się z tym czasem.
- Ręczny czas zostaje po zapisie, po Esc i po wybraniu spotu, aż operator włączy „Czas teraz”. Ponowne otwarcie logu zawsze włącza „Czas teraz”.
- Ręczny czas jest wyróżniony, a błędny albo przyszły czas blokuje zapis.
- Pogoda kosmiczna jest dopisywana według podanego czasu: wartości nieważne w tym czasie zostają puste.
- Układ Contest zawsze zapisuje czas bieżący.
- Zmiana czasu w Edycji QSO ustawia SFI, K i A ponownie. Gdy dla nowego czasu nie ma ważnej wartości, stara zostaje tylko przy zmianie czasu nie większej niż okres odświeżania tej wartości.
- Poza zakresem:
  - ręczny czas w układzie Contest,
  - czas lokalny i czas zakończenia QSO (`TIME_OFF`),
  - pobieranie historycznej pogody kosmicznej,
  - ręczne wpisywanie SFI, K i A w Edycji QSO.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities
- `qso-entry`: wybór czasu QSO w układzie Standard, jego trwałość, wyróżnienie i błędy.
- `qso-logging`: zapis nowego QSO z czasem podanym przez operatora, pogoda kosmiczna dla tego czasu i wpis w Dzienniku; pogoda kosmiczna po zmianie czasu w Edycji QSO.

## Impact

- `oxilog-core`: opcjonalny czas w zapisie nowego QSO i jego sprawdzenie, nowy rodzaj błędu „czas z przyszłości”; SFI, K i A w edycji QSO w obu bazach.
- `crates/app`: formularz i zapis New QSO, `locales/*.ftl`.
- Dokumentacja: `docs/shortcuts.md`.
- Bez zmiany schematu bazy i bez nowych zależności.
