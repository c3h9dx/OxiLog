# Propozycja: wspólny log na żywo i praca bez sieci

## Why

Po `add-postgres-backend` kilka komputerów może otworzyć ten sam log, ale QSO innej stacji widać dopiero po ponownym otwarciu, a bez sieci nie da się logować. Przy pracy w terenie, przez Wi-Fi albo w kilku operatorów to podstawowe potrzeby.

## What Changes

- **Cudze zmiany na żywo:** nowe, zmienione i usunięte QSO oraz Profile QSO z innych kopii programu pojawiają się same, razem z duplikatami, mnożnikami i dyplomami.
- **Lokalna kopia:** program trzyma na dysku kopię każdego otwieranego logu PostgreSQL.
- **Tryb offline:** po utracie połączenia log pozostaje otwarty. Nowe QSO trafiają do bufora na dysku, a QSO z serwera i Profile QSO są tylko do odczytu.
- **Bufor:** czekające QSO można poprawiać i usuwać, poza tymi, które mogły już dotrzeć na serwer. Bufor przetrwa zamknięcie programu.
- **Powrót sieci:** program sam wysyła bufor i wczytuje log z serwera od nowa.
- **Start bez sieci:** log otwarty wcześniej na tym komputerze można otworzyć bez połączenia.
- Poza zakresem:
  - ostrzeżenie o równoczesnej edycji tego samego QSO: nadal wygrywa ostatni zapis,
  - wspólna numeracja łączności: offline i między stacjami numery mogą się powtórzyć,
  - edycja offline QSO z serwera i Profili QSO,
  - pobieranie tylko zmian po przerwie: program wczytuje cały log.

## Capabilities

### New Capabilities

- `log-live-updates`: pokazywanie zmian z innych kopii programu w otwartym logu PostgreSQL.
- `log-offline`: lokalna kopia logu, tryb offline, bufor nowych QSO i jego wysyłka.

### Modified Capabilities

- `log-storage`: start bez sieci, utrata połączenia, niepewny zapis i praca kilku kopii programu.
- `app-log`: wpisy o trybie offline i wysyłce bufora.

## Impact

- Zależność: wdrożyć i zarchiwizować po `add-postgres-backend`, którego wymagania ta zmiana modyfikuje.
- `crates/core`: triggery powiadomień w schemacie PostgreSQL, nasłuch zmian, lokalna kopia i bufor, zdarzenia usługi bez polecenia.
- `crates/app`: odświeżanie okien, pasek stanu, znaczniki w oknie Log, blokada poleceń offline, Dziennik, teksty pl/en.
- Dane lokalne: nowy katalog `offline` w katalogu danych programu.
- Baza: tylko triggery i ich funkcja, bez nowych tabel i kolumn. Schemat SQLite logu bez zmian.
- Dokumentacja: `docs/postgresql.md`, `docs/schema.md`, `README.md`.
