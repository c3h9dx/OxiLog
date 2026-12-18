# Proposal

## Why

W zawodach wieloosobowych operatorzy teamu chcą widzieć, kto na którym stanowisku pracuje i na jakiej częstotliwości, żeby nie wchodzić sobie w drogę i szybko przekazywać stacje. Każda kopia programu zna już swoją nazwę stanowiska, operatora i (dzięki `add-rig-control`) częstotliwość radia; brakuje tylko wymiany tych danych w sieci lokalnej i pokazania ich na Band Mapie (lewa strona skali, zarezerwowana w `add-band-map`).

## What Changes

- **Wysyłanie obecności**: kopia programu wysyła w sieci lokalnej krótki pakiet JSON po UDP (broadcast) z nazwą stanowiska, operatorem, częstotliwością i emisją, przy każdej zmianie i co 5 s.
- **Odbiór obecności**: program zbiera pakiety innych stanowisk tego samego zespołu; stanowisko, od którego przez 15 s nic nie przyszło, znika.
- **Zespół**: pakiety innych zespołów w tej samej sieci są pomijane. Zespół wyznacza nazwa zespołu z karty Stanowisko, a gdy jest pusta, identyfikator otwartego logu (kopie pracujące na kopii tego samego pliku logu są wtedy w jednym zespole bez konfiguracji).
- **Lista adresów** dla sieci, w których broadcast nie przechodzi (VPN, routing): pakiety wysyłane także pod wpisane adresy IP.
- **Band Map**: stanowiska zespołu z bieżącego pasma po lewej stronie skali (operator i stanowisko przy częstotliwości).
- **Karta Stanowisko**: włączenie obecności (domyślnie wyłączone), nazwa zespołu, port UDP, lista adresów.
- **macOS**: opis uprawnienia „Sieć lokalna” w paczce, bez którego system po cichu blokuje broadcast.
- Poza zakresem: wymiana przez PostgreSQL (LISTEN/NOTIFY, w logu rozproszonym), czat i przekazywanie spotów między stanowiskami, szyfrowanie i uwierzytelnianie pakietów, multicast.

## Capabilities

### New Capabilities

- `station-presence`: wysyłanie i odbiór obecności stanowisk po UDP, treść pakietu, zespół, wygasanie, lista adresów, ustawienia na karcie Stanowisko.

### Modified Capabilities

- `band-map`: nowe wymaganie: stanowiska zespołu po lewej stronie skali.

## Impact

- **Kod aplikacji** (`crates/app`): gniazdo UDP (tokio) do wysyłania i odbioru, stan „stanowiska zespołu”, rysowanie po lewej stronie Band Mapy (algorytm podpisów z `add-band-map`), pola na karcie Stanowisko, tłumaczenia pl i en.
- **Zależności**: `serde_json` w aplikacji (format pakietu); `socket2` do opcji gniazda (broadcast, współdzielenie portu przez kilka kopii na jednym komputerze).
- **Paczka macOS**: wpis `NSLocalNetworkUsageDescription` w `Info.plist` (cargo-packager).
- **Sieć i prywatność**: pakiety zawierają operatora, nazwę stanowiska i częstotliwość i trafiają do wszystkich komputerów w sieci lokalnej; funkcja jest domyślnie wyłączona.
- **Zależność od zmian**: wymaga `add-rig-control` (częstotliwość) i `add-band-map` (lewa strona skali).
