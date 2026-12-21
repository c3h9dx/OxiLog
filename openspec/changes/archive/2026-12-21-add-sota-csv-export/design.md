## Kontekst

- Każde QSO ma kolumnę `sota_ref` (szczyt korespondenta). Własny szczyt `my_sota_ref` jest polem stacji: wartością efektywną jest nadpisanie z QSO, a bez niego wartość z profilu (widok `COALESCE`).
- `COMMENT` nie miał kolumny i leżał w `adif_extra`, a New QSO i Edycja QSO nie miały pola komentarza. Zasada projektu: pole, którego program używa, ma kolumnę w `qso`; `adif_extra` jest tylko na pola nieobsługiwane i niepoprawne wartości.
- Eksport ADIF czyta QSO funkcją `store().export_rows(ids, cb)`. Funkcja zwraca pełne `Qso` z wartościami efektywnymi i surowy tekst pól dodatkowych, w kolejności `qso_time, id`, strumieniowo. Zapis do pliku (`export_adif_file`) usuwa plik po błędzie.
- Okno zakresu eksportu ADIF (`AdifExport`, `ExportScope::All/Visible`, `visible_ids`) i domyślna nazwa pliku (`default_file_name`) są w `adif_app.rs`.
- `QsoRow` w oknie Log nie ma referencji SOTA. Liczby w oknie zakresu nie mogą więc pokazywać liczby QSO SOTA bez osobnego zapytania.
- Menu Dyplomy ma dziś jedną pozycję: `menubar.rs` (`"menu-awards"`) i `menu_macos.rs` (`awards_menu`).
- Format docelowy opisuje plik od użytkownika „Plik aktywacji / łowów SOTA w formacie TSV/CSV”: V2, CSV lub TSV, CR LF, kolejność chronologiczna, zmiana „Mój szczyt” kończy aktywację, każdy dzień aktywacji w osobnym pliku.

## Cele i poza zakresem

**Cele:**
- Plik, który baza SOTA przyjmie bez ręcznych poprawek, dla aktywacji, łowów i S2S w jednym pliku.
- Przewidywalny wynik: te same QSO dają ten sam plik.
- Jasna informacja o QSO pominiętych i o aktywacjach, które trzeba podzielić.

**Poza zakresem:**
- Wysyłanie pliku do bazy SOTA przez sieć (wymaga logowania i API SOTA).
- Format TSV i wybór separatora; zapisujemy tylko CSV.
- Automatyczny podział pliku na dni (użytkownik wybrał jeden plik z ostrzeżeniem).
- Sprawdzanie, czy referencja istnieje na liście szczytów SOTA; walidacja formatu referencji jest już przy zapisie QSO.

## Decyzje

1. **Budowa pliku w core, moduł `sota.rs`.** Czyste funkcje: `row(q, comment) -> Result<String, Skip>`, `mode(mode) -> &'static str`, `band(freq_hz, band) -> String`, `note(text) -> String` i `multi_day(rows) -> Vec<(summit, Vec<date>)>`. `Logbook::export_sota_file(ids, path) -> SotaExport { written, skipped: Vec<(call, time, reason)>, multi_day }` czyta QSO przez `export_rows` i pomija QSO bez obu referencji. Plik pisze `BufWriter`, a po błędzie albo przy zerze zapisanych wierszy go usuwa. Nowe żądanie usługi `Request::ExportSota { ids, path }` z odpowiedzią `Reply::SotaExported(SotaExport)`. *Alternatywa:* budowa w aplikacji z `log.rows`, ale wiersze nie mają referencji ani komentarza.

2. **Zakres jak w ADIF, bez liczby QSO SOTA w oknie.** Okno pokazuje liczbę QSO każdego zakresu (jak ADIF). Liczbę QSO SOTA podaje dopiero komunikat po zapisie. Oszczędza to zapytanie przy każdej zmianie filtrów. Okno jest osobnym stanem `SotaExport` w `OpenLog` i korzysta z `ExportScope` i `visible_ids`. Nazwę pliku daje `default_file_name` z nowym parametrem przyrostka i rozszerzenia (`-sota`, `csv`).

3. **Emisja.** Odwzorowanie na stałą listę SOTA: CW i CWR → CW; SSB, USB, LSB → SSB; FM; AM; DIGITALVOICE, DSTAR, DMR, C4FM, FREEDV, M17 → DV; ATV, SSTV, FAX, PHONE → Other; reszta → Data. Funkcja korzysta z `mode_group` tylko pośrednio: lista DV jest osobna, bo `mode_group` liczy fonię cyfrową jako Phone. PHONE idzie do Other, bo nie wiadomo, czy to SSB, czy FM.

4. **Pasmo.** Gdy jest `freq_hz`, zapis w MHz z zaokrągleniem do kHz, bez zer na końcu, z co najmniej jednym miejscem po kropce (`7.0MHz` jak w przykładzie SOTA). Zapis jest na liczbach całkowitych (Hz → kHz), bez `f64`, więc bez błędów zaokrągleń i zawsze z kropką. Bez częstotliwości: stała tabela SOTA dla 14 pasm z opisu, dla innych dolna granica z `band_edges`.

5. **Notatka.** Komentarz z kolumny `qso.comment` (D10). `"` zamieniany na `'`, CR i LF na spację, potem `trim`. Przy przecinku lub tabulatorze całe pole idzie w cudzysłów. Opis SOTA nie mówi, jak parser traktuje podwójne `""`, więc go nie używamy. Pozostałe pola (znaki, referencje, data) nie mogą zawierać przecinka. Znaki i referencje są sprawdzane przy zapisie QSO.

6. **Pomijanie.** Brak efektywnego `station_callsign` → `no station callsign`. Spacja w znaku własnym lub korespondenta → `space in callsign`. Powód jest po angielsku i trafia tylko do WARN w Dzienniku; komunikat na pasku stanu podaje sumę.

7. **Aktywacja w kilku dniach.** Po zapisie zbiór `my_sota_ref → zbiór dat UTC` z zapisanych wierszy. Szczyty z co najmniej dwiema datami, posortowane, trafiają do ostrzeżenia (tłumaczenie `sota-multi-day` z `$summit` i `$dates`). Ostrzeżenie pojawia się jako WARN na pasku stanu i w Dzienniku w tej samej, przetłumaczonej postaci, po jednym wpisie na szczyt.

8. **Komunikaty i Dziennik (źródło `sota`).**
   - Sukces: `sota-exported` (`$count`, `$skipped`, `$path`) przez `core.info`, czyli pasek stanu i Dziennik INFO w tym samym tekście.
   - Brak QSO: `sota-none` jako INFO.
   - Błąd: `sota-io` (`$error`) przez ERROR na pasku i w Dzienniku.
   - Pominięte QSO: angielski WARN `SOTA export skipped QSO with {call} {time}: {reason}`, stały tekst w kodzie.
   - Treści notatek nie ma w żadnym wpisie.

9. **Menu.** `menubar.rs`: `"menu-awards"` dostaje drugą pozycję `menu-export-sota` (`Command::ExportSota`, aktywna z logiem). `menu_macos.rs`: nowa `MenuItem` w `awards_menu`, dodana do `needs_log`. `Command::ExportSota` ma `needs_log() == true`.

10. **Kolumna komentarza.** `qso.comment TEXT` po `qth` w `0001_init.sql` i `q.comment` w widoku `qso_effective` (`0008_adif_extra.sql`), bez migracji. `comment` w `NewQso`, `QsoEdit` i `Qso` (bez `QsoRow`: Log nie ma kolumny komentarza). Walidacja jak imię i QTH, a CR i LF zamieniane na spację, bo ADIF `COMMENT` to jeden wiersz. Import ADIF mapuje `COMMENT` na kolumnę, eksport zapisuje go po `QTH`. Stare logi z `COMMENT` w `adif_extra` nie są przenoszone (zasada: bez zgodności wstecz przed 1.0). `contact_changed` nie obejmuje komentarza, więc Club Log nie dostaje `M`. Pole `Komentarz` (`field-comment`) w New QSO w układzie Standard, w wierszu z imieniem i QTH, i w Edycji QSO po QTH. `clear_contact` czyści je po zapisie. *Alternatywa:* zostawić `COMMENT` w `adif_extra` i dodać tylko edycję, ale to łamie zasadę kolumn i wymaga przepisywania kontenera przy każdej edycji.

## Ryzyka i kompromisy

- **Łów w środku aktywacji.** QSO bez własnego szczytu między QSO z tego samego szczytu przerywa aktywację w rozumieniu SOTA. → W praktyce QSO z profilu aktywacji mają szczyt z profilu. Plik zachowuje kolejność czasu i nie przestawia QSO. Ryzyko opisujemy w README.
- **Parser SOTA i UTF-8.** Opis nie podaje kodowania. → Zapis w UTF-8 bez BOM. Znaki i referencje są ASCII, więc kodowanie dotyczy tylko notatek.
- **Format daty `DD/MM/YY`** jest zalecany przez SOTA. Rok dwucyfrowy jest jednoznaczny dla QSO po 2000. Starsze QSO (przed 2002, początkiem SOTA) nie dotyczą programu.
- **Brak liczby QSO SOTA w oknie zakresu.** Użytkownik dowiaduje się o niej po zapisie, a przy zerze plik nie powstaje.
