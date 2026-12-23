# Design

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- `insert_import` w `store.rs` wybiera profil każdego QSO w transakcji: szuka pierwszego profilu o tych samych danych stacji, a gdy go nie ma, tworzy go z nazwą z `auto_profile_name`.
- `to_qso` zapisuje nieznane pola jako dodatkowe, więc bez obsługi nazwa trafiłaby do `adif_extra`.
- `from_qso` służy eksportowi do pliku i wysyłce do LoTW, eQSL i Club Log. `Qso` ma identyfikator profilu, ale nie ma jego nazwy.
- Nazwy profili nie są w bazie unikalne. `log-sync` też tworzy profile o tej samej nazwie.

## Goals / Non-Goals

**Goals:**

- Kolejny import plików z tego samego logu nie tworzy następnych kopii profilu.

**Non-Goals:**

- Rozpoznawanie, czy plik zapisał OxiLog. Wystarcza obecność pola.

## Decisions

### D1. Nazwa pola

`APP_OXILOG_PROFILE_NAME`, według wzoru ADIF `APP_{PROGRAMID}_{NAZWA}` dla `PROGRAMID` OxiLog. Inne programy mogą takie pole pominąć albo zachować. Odrzucone: identyfikator profilu obok nazwy. Pozwoliłby wiernie powiązać profile, ale wymagałby reguł dla sprzecznych danych i przerywania importu.

### D2. Zapis tylko w eksporcie do pliku

Pole dodaje `export_record`, a nie `from_qso`, więc nie dotyczy wysyłki do serwisów. Eksport wczytuje nazwy profili raz, przed odczytem QSO. Odrzucone: nazwa w `Qso`, bo zmieniłaby wszystkie miejsca, które budują ten typ.

### D3. Odczyt

`ImportedQso` dostaje opcjonalną nazwę profilu. Pierwsze niepuste wystąpienie jest odczytywane, a każde wystąpienie jest usuwane z pól dodatkowych, tak jak `COUNTRY`. Zachowane powtórzenie wracałoby w eksporcie jako nieaktualna nazwa.

### D4. Dopasowanie i nowy profil

Rekord z nazwą pasuje do profilu o tej samej nazwie i tych samych danych stacji. Rekord bez nazwy pasuje jak dotąd, po samych danych. Gdy pasuje kilka profili, wygrywa pierwszy według identyfikatora, tak jak dziś.

Nowy profil dostaje nazwę z pliku nawet wtedy, gdy jest zajęta. Odrzucone: dopisek jak w `auto_profile_name`. Następny plik z tą samą nazwą nie pasowałby wtedy do profilu z dopiskiem i tworzyłby kolejny.

Nazwa jest porównywana dokładnie, z wielkością liter, tak jak nazwy w `log-sync`.

### D5. Dziennik

Bez nowych wpisów. Podsumowanie importu podaje już liczbę utworzonych profili, a komunikat o eksporcie z liczbą QSO i plikiem trafia na pasek stanu i do Dziennika.

## Risks / Trade-offs

- [QSO z danymi stacji innymi niż jego profil, wczytane wcześniej do wskazanego profilu, utworzy przy imporcie drugi profil o tej samej nazwie] → Dane QSO pozostają poprawne. Oznaczenie nadpisań w pliku jest poza zakresem.
- [Po zmianie nazwy profilu nowe QSO ze starszego pliku utworzą profil o starej nazwie] → QSO można przenieść w Edycji QSO. QSO obecne już w logu są duplikatami i nie tworzą profili.
- [Dwa profile o tej samej nazwie są nie do odróżnienia na liście] → Występuje już dziś po synchronizacji. Lepsze oznaczenie na liście to osobna sprawa.
- [QSO bez profilu dostanie po imporcie profil] → Tak działa Auto dla każdego rekordu bez nazwy; README to opisuje.
