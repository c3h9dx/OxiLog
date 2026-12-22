# Design

## Context

Motywacja: proposal.md, „Why”. Profil w trybie Auto powstaje w `insert_import` (`crates/core/src/store.rs`), w tej samej transakcji co QSO, a nazwę nadaje `auto_profile_name`. Definicje zawodów (`Catalog`) wczytuje program (`crates/app`) z paczki i katalogu użytkownika. Rdzeń podczas importu ich nie zna.

## Goals / Non-Goals

**Goals:**

- Nazwa nadawana dalej w transakcji importu, z tą samą regułą zajętości nazw.
- Istniejące wywołania `import_adif` bez zmian.

**Non-Goals:**

- Zmiana klucza dopasowania profilu.
- Rozdzielanie kolejnych lat tych samych zawodów: mają te same dane stacji, więc trafiają do jednego profilu. Rok w nazwie byłby przez to mylący.

## Decisions

### D1. Program przekazuje nazwy zawodów do importu

`Catalog::names()` zwraca `ContestNames`: mapę identyfikatora wielkimi literami na nazwę. Identyfikator z kilku definicji nie trafia do mapy, tak samo jak przy automatycznym wyborze zawodów. Mapę niesie `Request::ImportAdif`, a przyjmuje ją `Logbook::import_adif_named`. `import_adif` zostaje i wywołuje ją z pustą mapą, tak jak `save_logged_adif` i `save_logged_adif_with`.

Rozważone: przekazanie całego `Catalog` do rdzenia (import potrzebuje tylko nazw) oraz zmiana nazwy po imporcie z programu (druga transakcja i chwilowo zła nazwa).

### D2. Kolejność prób nazwy

Dla zawodów: nazwa zawodów, potem z dopisanym znakiem i lokatorem, potem z numerem od 2. Bez `CONTEST_ID`: znak i lokator, potem z numerem, jak dotąd. Zajętość sprawdza lista profili trzymana w transakcji, razem z profilami utworzonymi w tym samym imporcie.

### D3. Dziennik bez nowych wpisów

Import już zapisuje podsumowanie INFO z liczbą utworzonych profili i błędy ERROR. Zmienia się tylko nazwa, więc wpisy zostają.

## Risks / Trade-offs

- [Nazwa zależy od definicji wczytanych w chwili importu] → Nazwa nie wpływa na dopasowanie, a użytkownik może ją zmienić w edytorze profilu.
- [Zmiana `add-qso-propagation-entry` zmienia wymaganie o dopasowaniu profilu] → Tutaj powstaje osobne wymaganie o nazwie, więc kolejność archiwizacji nie ma znaczenia.
