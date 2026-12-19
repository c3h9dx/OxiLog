# Projekt

## Kontekst

`Settings` ma `single_layout` i `multi_layout` (`Layout`: otwarte okna, prostokąty okien systemowych, drzewo ramek, okno główne). `Workspace` (`crates/app/src/windows.rs`) trzyma bieżący tryb okien, oba układy i zbiór otwartych okien; `switch` zapisuje otwarte okna do układu starego trybu i bierze układ nowego, a `App::after_update` otwiera i zamyka okna systemowe oraz ramki według `Workspace`. Tryb pracy to `Settings::work_mode`, zmieniany w `contest_app.rs` w czterech miejscach (wejście w zawody, wyjście, dwa przypadki błędu) i odtwarzany przy starcie.

## Cele i zakres

**Cele:** osobny `Layout` dla każdej pary tryb okien × tryb pracy i przełączanie układu przy zmianie trybu pracy.

**Poza zakresem:** inne ustawienia zależne od trybu pracy (rozpiętość Band Map, filtry), więcej niż dwa tryby pracy, układ zależny od konkretnych zawodów.

## Decyzje

1. **Zapis.** `Settings` dostaje `contest_single_layout: Option<Layout>` i `contest_multi_layout: Option<Layout>` (`#[serde(default)]`). Obecne pola pozostają układami Standard, więc stare `settings.ron` działają bez migracji. `None` oznacza „jeszcze nie zapisany”.
2. **Workspace.** `Workspace` dostaje bieżący tryb pracy i układy obu trybów pracy. Nowa metoda `set_work_mode(mode)` działa jak `switch`: zapisuje otwarte okna do układu dotychczasowego trybu pracy, bierze układ nowego (`None` → kopia bieżącego układu Standard, D3 propozycji), ustawia `restore`, `main_pending` i drzewo ramek. `save_into` zapisuje wszystkie cztery układy, `from_settings` wybiera układ według `work_mode`.
3. **Jedno miejsce przełączenia.** `App::after_update` porównuje `settings.work_mode` z trybem `Workspace` i przy różnicy woła `set_work_mode`, zanim zsynchronizuje okna. Obejmuje to wszystkie miejsca zmiany trybu pracy w `contest_app.rs` bez ich zmiany, także powrót do Standard po błędzie.
4. **Okna spoza układu pracy.** `Settings`, `EditQso` i `AppLog` przechodzą przez przełączenie bez zmian: ich stan otwarcia jest przenoszony z dotychczasowego zbioru otwartych okien do nowego, a nie brany z układu.
5. **Okno główne.** Prostokąt okna głównego należy do układu, więc przy zmianie trybu pracy okno główne przenosi się i zmienia rozmiar tak jak przy zmianie trybu okien (`main_pending`). Gdy prostokąty są równe (np. pierwsze wejście w Contest), nic się nie przesuwa.

## Ryzyka i kompromisy

- Przy starcie w trybie Contest, gdy odtworzenie zawodów się nie uda, program wraca do Standard i przełącza układ zaraz po uruchomieniu; okna mogą wtedy raz mignąć.
- Plik ustawień rośnie o dwa układy.
