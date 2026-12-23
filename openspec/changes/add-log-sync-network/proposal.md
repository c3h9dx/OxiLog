# Proposal

## Why

Zmiana `add-log-sync-import` ustala, jak uzgodnić log terenowy (slave) z głównym (master), ale nie daje użytkownikowi sposobu, żeby to zrobić. Brakuje znalezienia drugiego programu w sieci lokalnej, przesłania danych i okien.

## What Changes

- **Menu „Synchronizacja”** z poleceniami „Udostępnij log” i „Logi w sieci…”.
- **Udostępnianie (slave):** program ogłasza otwarty log w sieci lokalnej przez mDNS i udostępnia go po HTTP. Domyślnie wyłączone, kończy się razem z zamknięciem logu albo programu.
- **Logi w sieci (master):** lista udostępnionych logów i pole na adres wpisany ręcznie (VPN, sieci bez mDNS). Dla wybranego logu: „Pobierz log” i „Wyślij profile…”.
- **Przesył danych:** REST z danymi JSON, opisany w OpenAPI.
- **Pytania i raport:** okna zgody na kopie i duplikaty profili oraz raport importu z reguł `log-sync`.
- **Dziennik:** wpisy o udostępnianiu, połączeniach i wynikach.
- **macOS:** opis zgody „Sieć lokalna” obejmuje też synchronizację logów.

Poza zakresem:

- szyfrowanie, kody i klucze dostępu; do czasu osobnej zmiany każdy w tej samej sieci może pobrać udostępniony log i wysłać do niego profile,
- zgodność między wersjami programu, do wydania 1.0,
- obecność stanowisk i częstotliwości (`add-station-presence`),
- okno grupy QSO i aplikacja na telefon.

## Capabilities

### New Capabilities

- `log-sync-network`: udostępnianie logu w sieci lokalnej, wykrywanie udostępnionych logów, przesyłanie logu i profili oraz okna synchronizacji.

### Modified Capabilities

- `workspace-windows`: menu „Synchronizacja” w kolejności menu programu.

## Impact

- **Zależność od zmian:** wymaga `add-log-sync-import`.
- **Program** (`crates/app`): serwer i klient HTTP, mDNS, menu (także natywne macOS), okna, tłumaczenia pl i en, jedno ustawienie (ostatni wpisany adres).
- **Nowe zależności:** `mdns-sd` i `axum`; `gethostname` jest już w drzewie zależności; do testów `jsonschema`.
- **Baza:** bez zmian.
- **Dokumentacja:** `docs/sync-api.json` (OpenAPI), README, Pomoc, lista zmian.
- **Sieć i prywatność:** przy włączonym udostępnianiu log jest dostępny bez hasła i bez szyfrowania dla całej sieci.
