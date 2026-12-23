# Proposal

## Why

Profil QSO miesza dane o tym, skąd nadaje stacja (znak, lokator, referencje), z danymi o tym, czym nadaje (moc, sprzęt, antena), które mogą się zmieniać w trakcie pracy z tego samego miejsca. Współrzędne powtarzają lokator i mogą być z nim sprzeczne, a wysokości, sprzętu i anteny program do niczego nie używa. Profil ma zawierać tylko to, co jest wspólne dla wszystkich jego QSO. Bez tego nie da się też wiarygodnie sprawdzić ani odtworzyć profilu z pliku ADIF.

## What Changes

- **BREAKING** Z Profilu QSO znika sześć pól: moc, sprzęt, antena, szerokość i długość geograficzna oraz wysokość n.p.m.
- **BREAKING** Z QSO znika pięć z nich. Zostaje moc, jako zwykłe pole QSO bez dziedziczenia.
- Moc wpisuje się przy pojedynczym QSO. Po zapisie pole jest puste, a program niczego nie podpowiada.
- `MY_SIG` i `MY_SIG_INFO` działają jak referencje SOTA, POTA i WWFF: w QSO z profilem są tylko do odczytu i liczą się do dopasowania profilu w imporcie Auto. W interfejsie nazywają się „Inny program lub wydarzenie” i „Referencja programu lub wydarzenia”.
- W QSO z profilem nie ma już pól stacji do nadpisania, więc znika cofanie pojedynczego nadpisania.
- Import ADIF i zapis z WSJT-X zachowują usunięte pola jako pola dodatkowe. Eksport oddaje je bez zmian.
- Mapa bierze pozycję własnej stacji tylko z lokatora.
- W ARRL DX program nie podpowiada mocy w grupie nadawanej. Operator wpisuje ją raz, a wartość zostaje na kolejne QSO.

Poza zakresem:

- zapamiętywanie mocy między QSO i moc w układzie Contest,
- nazwa i identyfikator Profilu QSO w pliku ADIF (osobna zmiana),
- pola `SIG` i `SIG_INFO` korespondenta,
- przenoszenie danych z istniejących logów: przed pierwszym wydaniem log tworzy się od nowa.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `qso-profiles`: lista pól Profilu QSO.
- `qso-logging`: moc jako pole QSO, wszystkie pola stacji tylko do odczytu przy profilu, zapis z WSJT-X i zmiana profilu.
- `qso-entry`: moc w New QSO i w układzie Contest.
- `contests`: moc w grupie nadawanej bez podpowiedzi z profilu.
- `adif-exchange`: dopasowanie Auto po 16 polach, moc i nieobsługiwane dane stacji.
- `map-view`: pozycja własnej stacji z lokatora.
- `log-view`: dane stacji i moc w Edycji QSO.
- `qsl-confirmations`: zmiana mocy nie zmienia stanu Club Log.

## Impact

- **Baza** (`crates/core/migrations/sqlite`): kolumny `qso_profile` i `qso` oraz widok `qso_effective`, w istniejących plikach. Logi deweloperskie trzeba utworzyć od nowa.
- **Rdzeń** (`crates/core`): lista pól stacji, moc w modelu QSO, ADIF, zapis z WSJT-X, `log-sync`, pozycja stacji.
- **Program** (`crates/app`): edytor profilu, New QSO, Edycja QSO, ostrzeżenie WSJT-X, tłumaczenia pl i en.
- **Synchronizacja logów:** `docs/sync-api.json` i typy API. Wymaga ukończonej `add-log-sync-network`.
- **Zawody:** `contests/arrl-dx-cw.ron`, `contests/arrl-dx-ssb.ron` i lista pól `from_profile` w `docs/contest-definitions.md`.
- **Dokumentacja:** `README.md`, `docs/schema.md`.
- **Zależności i wysyłka do serwisów:** bez zmian; LoTW, eQSL i Club Log nie dostają tych pól.
