# Proposal

## Why

Po każdym uruchomieniu programu i otwarciu logu nie ma aktywnego Profilu QSO, więc przed pierwszym QSO trzeba go wybrać ręcznie. Operator pracujący zwykle z jednego profilu traci na tym czas, a przy pośpiechu dostaje odmowę zapisu QSO.

## What Changes

- **Zapamiętanie profilu:** program zapamiętuje ostatnio aktywny Profil QSO osobno dla każdego logu, w lokalnych ustawieniach tej kopii programu, nie w logu. Dwie kopie programu na jednym logu mogą więc mieć różne profile.
- **Aktywacja przy otwarciu logu:** po otwarciu logu, także przy starcie programu, zapamiętany profil staje się aktywny.
- **Profil, którego nie ma:** gdy zapamiętany profil został usunięty, program działa jak dziś: brak aktywnego profilu i informacja w New QSO.
- **Plik ustawień:** wymaganie o ustawieniach lokalnych mówi wprost, że wszystkie ustawienia tej kopii programu są w jednym pliku tekstowym czytelnym dla człowieka (`settings.ron`, format RON z wcięciami), razem z układem okien. Tak już jest; zmiana tylko to zapisuje i dopisuje do pliku profile.
- Poza zakresem: zmiana formatu pliku ustawień, rozdzielenie układu okien do osobnego pliku.

## Capabilities

### New Capabilities

(brak)

### Modified Capabilities

- `qso-profiles`: nowe wymaganie: aktywny Profil QSO przywracany po otwarciu logu.
- `app-settings`: zmienione wymaganie „Ustawienia kopii programu przechowywane lokalnie” (ostatni Profil QSO każdego logu, pełna lista ustawień lokalnych) i nowe wymaganie „Plik ustawień czytelny dla człowieka”.

## Impact

- **Kod aplikacji** (`crates/app`):
  - `Settings` dostaje pole `last_profiles: BTreeMap<Uuid, Uuid>` (identyfikator logu → identyfikator profilu), z wartością domyślną, więc stare pliki ustawień czytają się bez zmian;
  - zapis pola po każdej zmianie aktywnego profilu;
  - aktywacja po wczytaniu listy profili otwartego logu.
- **Rdzeń i baza:** bez zmian. Identyfikator logu jest już w `LogInfo.log_id`, a aktywacja używa istniejącego `Request::SetActiveProfile`.
- **Dokumentacja:** README, opis pliku ustawień.
