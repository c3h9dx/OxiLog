# Proposal

## Why

ADIF to wspólny format wymiany logów między programami krótkofalarskimi, serwisami (LoTW, eQSL, QRZ, Club Log) i menedżerami dyplomów. Bez importu nie da się przenieść do HLog dotychczasowego logu. Bez eksportu łączności z HLog nie trafią do innych programów ani serwisów.

## What Changes

- **Menu Log:** nowe polecenia „Importuj ADIF…” i „Eksportuj ADIF…”. Oba wymagają otwartego logu, są w natywnym menu macOS i w pasku menu w oknie.
- **Import pliku `.adi` do otwartego logu:**
  - Przed importem użytkownik wybiera Profil QSO. Dane stacji z pliku (np. `STATION_CALLSIGN`, `MY_GRIDSQUARE`, `TX_PWR`) nadpisują w danym QSO wartości z Profilu.
  - Operator pochodzi z pola `OPERATOR` w pliku, a gdy go brak, QSO jest bez operatora.
  - Rekord bez wymaganych pól (znak, data i czas, pasmo albo częstotliwość, emisja) jest pomijany.
  - Duplikat jest pomijany. Duplikat to QSO z tym samym znakiem, pasmem i emisją, z czasem różnym najwyżej o 5 minut, już w logu albo wcześniej w tym samym pliku.
  - Po imporcie pojawia się raport: zaimportowane, duplikaty, odrzucone z powodem, pola zachowane jako dodatkowe.
- **Dodatkowe pola ADIF w QSO:**
  - Pola, których HLog nie obsługuje (np. `NAME`, `QTH`, `COMMENT`, `QSL_SENT`, `CONTEST_ID`), są zapisywane w QSO bez zmian i wracają przy eksporcie.
  - Tak samo zapisywana jest wartość znanego pola, której nie da się przyjąć (np. niepoprawny lokator).
  - Pól dodatkowych nie edytuje się w programie. Edycja QSO ich nie zmienia.
- **Eksport do pliku `.adi`:**
  - Do wyboru: cały log albo QSO widoczne w oknie Log po filtrach.
  - Plik zawiera wartości efektywne pól stacji, operatora, referencje korespondenta i pola dodatkowe, a w nagłówku wersję ADIF i nazwę programu.
- **Wspólny parser ADIF w rdzeniu.** Zaplanowany import potwierdzeń QSL z `add-dxcc` korzysta z niego zamiast z własnego.
- Poza zakresem:
  - format ADX (XML);
  - import do nowego logu jednym poleceniem (najpierw trzeba utworzyć log);
  - scalanie duplikatu z istniejącym QSO (dopisywanie pól);
  - edycja pól dodatkowych;
  - eksport zaznaczonych QSO (okno Log ma zaznaczenie pojedynczego wiersza);
  - wysyłanie do serwisów.

## Capabilities

### New Capabilities

- `adif-exchange`: polecenia importu i eksportu ADIF, odczyt i zapis formatu `.adi`, odwzorowanie pól ADIF na pola QSO, duplikaty, raport importu, zakres eksportu.

### Modified Capabilities

- `qso-logging`: nowe wymaganie: dodatkowe pola ADIF zachowywane w QSO, nieedytowane i nienaruszane przez Edycję QSO.

## Impact

- **Baza (log):** migracja `0004_adif_extra.sql` dodaje do `qso` kolumnę `adif_extra` (tekst z polami dodatkowymi w zapisie ADIF). Nowy wpis w `docs/schema.md`. Numer migracji przesuwa się, jeśli `add-dxcc` wejdzie wcześniej.
- **Rdzeń** (`crates/core`):
  - moduł `adif`: parser i zapis `.adi`, odwzorowanie pól, emisje z `SUBMODE`, pasmo z częstotliwości;
  - zapis paczki QSO w jednej transakcji z podanym czasem i operatorem;
  - wyszukiwanie duplikatów;
  - eksport z `qso_effective`.
- **Kod aplikacji** (`crates/app`):
  - polecenia `ImportAdif` i `ExportAdif` w menu Log;
  - okno importu (plik, Profil QSO, raport) i okno eksportu (zakres);
  - praca w tle bez blokowania interfejsu;
  - odświeżenie listy QSO po imporcie;
  - tłumaczenia pl i en.
- **Zmiana `add-dxcc`:** zadanie 2.4 korzysta z parsera z tej zmiany; trzeba to dopisać w jej design i zadaniach przy wdrażaniu tej, która pójdzie druga.
- **Zależności:** brak nowych.
- **Wydajność:** import 100 000 QSO i eksport logu 100 000 QSO w kilka sekund, z paskiem postępu. Wyniki pomiaru w opisie przeglądu.
