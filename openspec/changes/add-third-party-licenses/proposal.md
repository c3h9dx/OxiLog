# Proposal

## Why

Do programu trafia ok. 500 pakietów Rusta oraz Hamlib, `libusb` i `winpthreads`. Licencje MIT, BSD, ISC i Apache pozwalają rozdawać program pod warunkiem dołączenia not o prawach i tekstów licencji, a GPL wymaga dołączenia własnego tekstu. Dzisiejsze paczki mają najwyżej licencje Hamlib i `libusb`, więc trzeba to uzupełnić przed publicznym wydaniem.

## What Changes

- **Noty bibliotek:** nowy katalog `licenses` w repozytorium z notami pakietów Rusta, biblioteki standardowej Rusta, Hamlib, `libusb` i `winpthreads`.
- **Paczki:** `OxiLog.app`, AppImage, `.zip` i `.msi` zawierają tekst GPL i wszystkie pliki z `licenses`. Dotychczas `OxiLog.app` nie miała żadnych licencji.
- **Kontrola w CI:** przebieg kończy się błędem, gdy noty nie odpowiadają `Cargo.lock` albo gdy nowa zależność ma licencję spoza listy zgodnych z GPL v3.

Poza zakresem: licencja samego OxiLog (zmiana `add-gpl-license`), wyświetlanie not w programie, podpisywanie i wydania na GitHubie.

## Capabilities

### New Capabilities

- `third-party-licenses`: licencje i noty bibliotek w paczkach oraz zgodność licencji zależności z GPL v3.

### Modified Capabilities

Brak.

## Impact

- **Nowe pliki:** katalog `licenses`, `about.toml`, `about.hbs`, `scripts/update-licenses.sh`, `scripts/check-licenses.sh`.
- **Pakowanie i CI:** `crates/app/Cargo.toml`, `packager-linux.toml`, `packager-windows.toml`, `build.yml`, `ci.yml`.
- **Dokumentacja:** `README.md`.
- **Rozmiar:** paczki rosną o ok. 2 MB tekstu przed kompresją.
- **Narzędzia:** `cargo-about` jest potrzebne tylko do odświeżania not i w CI, a nie do budowania ani pakowania. Kod programu, zależności, baza i sieć bez zmian.
- **Inne otwarte zmiany:** `add-hamlib-platforms` (zadania 3.1 i 3.2) dotyczy tych samych plików pakowania i `build.yml`, ale innych wpisów. `add-gpl-license` jest niezależna.
