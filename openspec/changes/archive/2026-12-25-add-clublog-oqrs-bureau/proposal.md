# Proposal

## Why

Korespondenci proszą o kartę QSL przez biuro w Club Log OQRS, ale REST API Club Log nie podaje próśb przez biuro. Są tylko w pliku ADIF ze strony Club Log, osobnym dla każdego znaku stacji. Dziś operator musi przepisać każdą prośbę do Edycji QSO, a zwykły odczyt pól pliku byłby błędny, bo Club Log podaje w nim `QSL_RCVD` Y, choć żadna karta nie przyszła.

## What Changes

- Polecenie QSL → „Importuj prośby o karty z Club Log…” wczytuje plik „OQRS ADIF Download” i oznacza istniejące QSO. Nie dodaje QSO.
- Prośba przez biuro ustawia w pasującym QSO kartę „w kolejce do druku” (`QSL_SENT` Q) i drogę „biuro” (`QSL_SENT_VIA` B), więc karta od razu jest w oknie „Drukuj karty QSL”.
- `QSL_RCVD` i `QSLRDATE` z pliku nie zmieniają potwierdzenia kartą.
- Prośba pasuje tylko do QSO znaku stacji, dla którego powstał plik.
- Karty wysłane i „nie wysyłać” zostają bez zmian, a ten sam plik można wczytać ponownie.
- Po imporcie jest raport, prośby bez QSO są problematycznymi wpisami, a wynik trafia do Dziennika.
- Poza zakresem:
  - prośby direct i pobieranie z API: zmiana `add-clublog-oqrs`,
  - pobieranie pliku przez program (wymagałoby hasła do Club Log),
  - zamykanie próśb w Club Log po wydruku.

## Capabilities

### New Capabilities
- `qsl-requests`: import próśb korespondentów o kartę QSL z pliku Club Log OQRS: rozpoznanie pliku, dopasowanie do QSO, zmiana stanu własnej karty, raport i wpisy w Dzienniku.

### Modified Capabilities
- `workspace-windows`: nowe polecenie w menu QSL.

## Impact

- `oxilog-core`: odczyt znaku stacji z nagłówka pliku Club Log, dopasowanie próśb do QSO, zapis stanu i drogi karty w SQLite i PostgreSQL, nowe żądanie usługi logu.
- `crates/app`: polecenie w menu w oknie i w menu macOS, wybór pliku, raport, wpisy w Dzienniku, `locales/*.ftl`.
- Dokumentacja: `docs/qsl.md`.
- Bez zmiany schematu bazy, bez nowych zależności i bez połączeń z internetem.
