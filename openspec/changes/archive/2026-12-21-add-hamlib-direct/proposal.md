# Proposal

## Why

Przez `rigctld` OxiLog dostaje częstotliwość z pamięci podręcznej `rigctld`: u użytkownika (radio sieciowe, `-m 2047`) cache ma 1000 ms, więc przy kręceniu gałką pole częstotliwości i pasma spóźnia się o 1–1,5 s (pomiar: odczyt z cache trwa 0,3–1,3 ms, a po `\set_cache 0` 2–9 ms, czyli radio odpowiada szybko). Inne logi łączą się z radiem same, bez osobnego programu do uruchamiania. OxiLog ma umieć to samo: osadzić Hamlib, łączyć się z radiem bezpośrednio i samemu pilnować świeżości odczytu, a połączenie przez `rigctld` zostawić dla pracy razem z programami cyfrowymi.

## What Changes

- **Bezpośrednie połączenie z radiem przez bibliotekę Hamlib**: OxiLog ładuje `libhamlib` i otwiera radio sam: model z listy Hamlib, port szeregowy z prędkością albo adres sieciowy radia (np. `192.168.33.100:9200`).
- **Wybór sposobu połączenia na karcie Radio**: `rigctld` (jak dotąd, domyślnie) albo bezpośrednio. Pozostałe zachowania sterowania radiem (podążanie New QSO, przestrajanie z innych okien, pasek stanu, ponowne łączenie) działają tak samo w obu sposobach.
- **Świeży odczyt**: przy połączeniu bezpośrednim OxiLog wyłącza pamięć podręczną Hamlib, więc każdy odczyt pyta radio. Przy `rigctld` nowa opcja „Wyłącz pamięć podręczną rigctld” (domyślnie wyłączona, bo dotyczy też innych programów podłączonych do tego samego `rigctld`).
- **Hamlib dołączony do paczki macOS** (`OxiLog.app`), ładowany dynamicznie; gdy biblioteki nie ma, połączenie bezpośrednie jest niedostępne z wyjaśnieniem, a `rigctld` działa dalej.
- Zmienia decyzję D1 z `add-rig-control` (odrzucone linkowanie `libhamlib`): biblioteka jest ładowana dynamicznie, więc nie ma statycznego linkowania LGPL ani zależności przy budowaniu.
- Poza zakresem: paczki Windows i Linux z Hamlib (w `add-platforms`; na Linuksie biblioteka systemowa), udostępnianie radia innym programom przez OxiLog (serwer zgodny z `rigctld`), PTT, split, kilka radiotelefonów.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `app-log`: odczyty stanu radia bez wpisów DEBUG (przy odstępie 50 ms byłoby ich za dużo).
- `rig-control`: drugi sposób połączenia (bezpośrednio przez Hamlib), wybór sposobu i pola połączenia bezpośredniego na karcie Radio, świeżość odczytu (pamięć podręczna), zachowanie bez biblioteki Hamlib. Specyfikacja powstaje w `add-rig-control`, który musi być zarchiwizowany przed tą zmianą.

## Impact

- **Kod aplikacji** (`crates/app`): moduł ładujący `libhamlib` i wywołujący jej funkcje w osobnym wątku (wywołania są blokujące), drugi sposób połączenia w `rig.rs` z tymi samymi zdarzeniami (`RigEvent`) i poleceniami (`RigCommand`), karta Radio (sposób połączenia, model, port albo adres, prędkość, opcja cache `rigctld`), tłumaczenia pl i en.
- **Zależności**: nowy crate do ładowania bibliotek dynamicznych (`libloading`); Hamlib nie jest potrzebny do budowania ani testów.
- **Paczka macOS**: `libhamlib` (i jej zależności, np. `libusb`) w `OxiLog.app/Contents/Frameworks`, konfiguracja `cargo-packager`; README: licencja LGPL Hamlib i podmiana biblioteki.
- **Ustawienia**: nowe pola w `Settings.rig` z wartościami domyślnymi, stare `settings.ron` wczytują się bez zmian (sposób: `rigctld`).
