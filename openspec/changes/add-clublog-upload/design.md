# Design

## Context

- `add-online-services` daje:
  - `Uploader` i przebieg „Wyślij oczekujące”,
  - wybór QSO ze stanem „do wysłania” i `M`,
  - zapis wyniku,
  - stan `M` ustawiany przy edycji pól łączności.
- `add-callbook-lookup` daje kartę Serwisy i typ `Account`.
- Club Log ma dwa interfejsy wysyłki:
  - `realtime.php`: jedno QSO, wynik w kodzie HTTP i treści,
  - `putlogs.php`: plik, przetwarzany asynchronicznie.

  Oba wymagają `email`, `password`, `callsign` i `api`.

## Goals / Non-Goals

**Goals:**
- Wynik dla każdego QSO przy typowej, małej wysyłce po sesji.
- Sprawne pierwsze wgranie całego logu.

**Non-Goals:**
- Usuwanie QSO z Club Log, także dawnej wersji QSO zmienionego po wysłaniu.
- Sprawdzanie po wysłaniu pliku, czy Club Log przetworzył go poprawnie.

## Decisions

### D1. Próg 50 QSO: `realtime.php` albo `putlogs.php`

- **Do 50 QSO** program wysyła kolejno `POST https://clublog.org/realtime.php` (formularz `email`, `password`, `callsign`, `api`, `adif`).
  - Odpowiedzi:
    - 200 z „OK” albo „Updated QSO” → przyjęte,
    - 200 z „Dupe” → już obecne,
    - 400 z treścią → odrzucone z tą przyczyną,
    - 403 → `AuthRejected`, z przerwaniem pętli.
  - Wynik zapisujemy po każdym QSO, a nie na końcu, żeby przerwanie (403, brak sieci) nie gubiło przyjętych.
- **Powyżej 50 QSO** program wysyła `POST https://clublog.org/putlogs.php` jako `multipart/form-data` z tymi samymi polami, plikiem `file` i `clear=0`. Odpowiedź 200 oznacza przyjęcie wszystkich, 403 to `AuthRejected`, a inne kody to błąd bez zmian stanów.

Próg chroni Club Log przed setkami zapytań `realtime.php`, o co prosi jego dokumentacja dla deweloperów, a przy zwykłej wysyłce po sesji daje wynik dla każdego QSO. Wartość jest stałą w kodzie, nie ustawieniem.

*Alternatywa:* zawsze `putlogs.php`. Odrzucona, bo nie daje wyniku dla pojedynczego QSO ani informacji o odrzuconych. Zawsze `realtime.php` też odrzucona, bo pierwsze wgranie dużego logu trwałoby długo i obciążało serwis.

### D2. Treść rekordu

Rekord budujemy eksportem ADIF z `oxilog-core`, zawężonym do pól z wymagania „Zawartość wysyłki do Club Log”. Potwierdzenia (`QSL_RCVD`, `LOTW_QSL_RCVD`) wysyłamy, bo Club Log z nich liczy statystyki potwierdzonych krajów.

### D3. Dane logowania

`password` i `api` to `Secret`. Wysyłamy je w treści formularza, nigdy w adresie. Sekcja Ustawień zaleca hasło aplikacji Club Log zamiast głównego hasła konta.

## Risks / Trade-offs

- [QSO zmienione po wysłaniu w znaku, czasie albo paśmie Club Log zapisze jako nowe, a stara wersja zostanie] → Opisane w pomocy sekcji Club Log. Usuwanie z Club Log to osobna przyszła zmiana, która będzie musiała pamiętać pierwotne wartości.
- [Plik przyjęty przez `putlogs.php` może zostać później częściowo odrzucony przez Club Log] → Raport mówi wprost, że wyniku dla pojedynczych QSO nie ma. Operator widzi wynik w Club Log.
- [Klucz API, który użytkownik zdobył dla innego programu, może zostać przez Club Log unieważniony] → Odmowa daje `AuthRejected` z jasnym komunikatem. Zmiana klucza w Ustawieniach odblokowuje serwis.

## Migration Plan

Nie dotyczy.
