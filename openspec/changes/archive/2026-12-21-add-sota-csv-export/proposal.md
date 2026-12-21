## Uzasadnienie

Łączności SOTA trzeba dziś przepisywać ręcznie do bazy SOTA albo eksportować w ADIF i przerabiać w arkuszu. Baza SOTA przyjmuje jednorazowo wiele łączności w pliku CSV lub TSV w formacie V2. W jednym pliku mieszczą się aktywacje, łowy i łączności szczyt–szczyt (S2S). OxiLog ma już w każdym QSO referencję szczytu korespondenta (`SOTA_REF`) i własnego szczytu (`MY_SOTA_REF`, z profilu albo nadpisaną w QSO), więc może taki plik zapisać sam.

## Zakres zmian

- Nowa pozycja **Eksportuj SOTA CSV…** w menu **Dyplomy** (Windows, Linux i macOS), pod pozycją Dyplomy, aktywna przy otwartym logu.
- Okno wyboru zakresu jak w eksporcie ADIF: cały log albo QSO widoczne w oknie Log po filtrach. Potem okno zapisu pliku z nazwą `<nazwa logu>-sota-RRRR-MM-DD.csv`.
- Eksport obejmuje QSO z zakresu, które mają `MY_SOTA_REF` (aktywacja), `SOTA_REF` (łów) albo obie referencje (S2S). Pozostałe QSO pomija.
- Plik CSV w formacie V2 bazy SOTA, bez nagłówka, z wierszami zakończonymi CR LF, w kolejności chronologicznej. Każdy wiersz ma 10 pól: `V2`, własny znak, własny szczyt (pusty przy łowie), datę `DD/MM/YY`, czas UTC `HHMM`, częstotliwość w MHz albo pasmo, emisję SOTA, znak korespondenta, szczyt korespondenta i notatkę.
- Emisje odwzorowane na listę SOTA: CW, SSB, FM, AM, DV, Data i Other.
- Notatka to komentarz QSO. Program bierze go w cudzysłów, gdy zawiera przecinek lub tabulator, a cudzysłów zamienia na apostrof.
- Komentarz dostaje własną kolumnę `comment` (ADIF `COMMENT`), bo program go teraz używa. Import zapisuje `COMMENT` w kolumnie, a nie w polach dodatkowych, eksport ADIF bierze go z kolumny. New QSO w układzie Standard i Edycja QSO dostają pole Komentarz. Zmiana komentarza nie ustawia stanu Club Log „zmienione po wysłaniu”, bo Club Log go nie dostaje.
- QSO bez własnego znaku albo ze spacją w znaku nie trafia do pliku. Podsumowanie podaje liczbę takich QSO.
- Jeden plik zawsze. Gdy ten sam własny szczyt występuje w kilku dniach UTC, program ostrzega po zapisie, że baza SOTA potraktuje je jako jedną aktywację i plik trzeba podzielić na dni. Ostrzeżenie podaje szczyty i daty.
- Wpisy w Dzienniku: INFO o zapisie z liczbami, WARN o pominiętych QSO i o aktywacjach w kilku dniach, ERROR przy błędzie zapisu. Wpisy nie zawierają treści notatek.

## Funkcje

### Nowe funkcje

- `sota-export`: eksport QSO SOTA do pliku CSV w formacie V2 bazy SOTA: wybór QSO, pola, odwzorowanie emisji i pasma, kolejność, pomijane QSO, ostrzeżenie o aktywacjach w kilku dniach i wpisy w Dzienniku.

### Zmieniane funkcje

- `awards`: menu Dyplomy ma drugą pozycję, Eksportuj SOTA CSV…, i leży między menu Contest a Okno.
- `qso-logging`: komentarz do QSO.
- `qso-entry`: pole Komentarz w New QSO (układ Standard).
- `adif-exchange`: `COMMENT` jako pole QSO, a nie pole dodatkowe.
- `qsl-confirmations`: zmiana komentarza nie zmienia stanu Club Log.

## Wpływ

- Nowy moduł w core z budową pliku SOTA (pola, emisja, pasmo, cytowanie, ostrzeżenia) i polecenie usługi zapisu do pliku. Odczyt QSO korzysta z istniejącego `export_rows` (z polami dodatkowymi, w kolejności czasu).
- Aplikacja: nowe polecenie menu w `menubar.rs` i `menu_macos.rs`, okno zakresu i zapis pliku, komunikaty PL i EN.
- Testy core i aplikacji, README.
- Schemat bazy: kolumna `qso.comment` w `0001_init.sql` i w widoku `qso_effective` w `0008_adif_extra.sql`, bez nowej migracji (program przed wydaniem 1.0). Dokumenty `docs/schema.md` i `docs/review-schematu-adif.md`.
