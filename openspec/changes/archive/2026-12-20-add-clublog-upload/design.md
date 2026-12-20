# Design

## Context

- `add-online-services` daje:
  - `Uploader` i przebieg „Wyślij oczekujące”,
  - wybór QSO ze stanem „do wysłania” i `M`,
  - zapis wyniku,
  - stan `M` ustawiany przy edycji pól łączności.
- `add-callbook-lookup` daje kartę Serwisy.
- Club Log ma dwa interfejsy:
  - dawne API (`realtime.php`, `putlogs.php`): e-mail, hasło aplikacji i klucz dewelopera. Według dokumentacji Club Log (stan na 2026-11) nie jest dostępne dla nowych programów.
  - REST API (`https://clublog.org/api/v1`): token użytkownika w nagłówku `Authorization: Bearer`, JSON.
- Wybór REST API zapadł podczas wdrażania, po sprawdzeniu dokumentacji (zadanie 1.2 pierwszej wersji planu).

## Goals / Non-Goals

**Goals:**
- Wynik dla każdego QSO przy każdej wysyłce, także przy pierwszym wgraniu dużego logu.
- QSO przyjęte przed błędem albo odmową zachowują stan „wysłane”.

**Non-Goals:**
- Dawne API Club Log.
- Wysyłka pliku ADIF do kolejki Club Log (`/api/v1/logs/{call}/uploads`): asynchroniczna, wymaga odpytywania o wynik.
- Usuwanie QSO z Club Log, także dawnej wersji QSO zmienionego po wysłaniu.

## Decisions

### D1. Paczki po 100 QSO przez `/api/v1/qso/batch`

Program dzieli oczekujące QSO na paczki po najwyżej 100 i wysyła je kolejno: `POST https://clublog.org/api/v1/qso/batch`, `Content-Type: application/json`, treść `{"qsos": [...]}`. Club Log liczy paczkę jako jedno zapytanie z dziennego limitu wysyłki QSO (zwykle 10 000 na dobę UTC), a każde QSO dostaje własny wynik.

Odpowiedź 200 to `{"results": [{"status", "qsoid", "message", "test_mode"}]}`, z wynikami w kolejności wysłanych QSO, bez numeru pozycji. Gdy liczba wyników nie zgadza się z liczbą QSO, to błąd protokołu. Wynik QSO:
- `created` albo `updated` → przyjęte,
- `duplicate` → już obecne,
- `rejected` → odrzucone z przyczyną z `message`. Tak przychodzi też znak stacji spoza konta tokenu: Club Log odrzuca każde QSO paczki przy kodzie 200, a nie zwraca 403,
- `test_mode: true` → odrzucone z przyczyną z `message` (D5).

Błąd całej paczki ma treść `{"error": {"code", "message", "details"}}`:
- 401 → `AuthRejected` (zły albo cofnięty token), koniec wysyłki,
- 403 → `AuthRejected` (znak spoza konta, gdyby Club Log zwrócił go dla całej paczki), koniec wysyłki,
- 429 → koniec wysyłki z błędem limitu i czasem z `Retry-After`,
- 422 → błąd protokołu z `message`, koniec wysyłki,
- inny kod albo odpowiedź, której nie da się odczytać → błąd serwera albo protokołu, koniec wysyłki.

Próbki odpowiedzi są w `crates/app/tests/data/clublog/`, zapisane tokenem testowym. Kształt odpowiedzi normalnego tokenu i błędu 429 opisuje dokumentacja; tokenem testowym nie da się ich wywołać.

Program nie ponawia nieudanej paczki: dokumentacja Club Log każe przerwać powtarzane nieudane zapytania i pokazać błąd użytkownikowi.

*Alternatywy:* pojedyncze `POST /api/v1/qso` dla każdego QSO zużywa limit szybciej i trwa dłużej, a wysyłka pliku nie daje wyniku od razu. Obie odrzucone.

### D2. Treść rekordu

Każde QSO w paczce to `{"call": <znak stacji QSO>, "adif": <rekord>}` (D8). Rekord budujemy eksportem ADIF z `oxilog-core`, zawężonym do pól z wymagania „Zawartość wysyłki do Club Log”. Potwierdzenia (`QSL_RCVD`, `LOTW_QSL_RCVD`) wysyłamy, bo Club Log liczy z nich statystyki potwierdzonych krajów.

### D3. Token

Token to `Secret`: zaszyfrowany w pliku ustawień, zamaskowany w interfejsie, wysyłany tylko w nagłówku `Authorization`, nigdy w adresie ani we wpisach Dziennika. To jedyne dane konta w Ustawieniach: program nie prosi o hasło konta ani o znak logu.

### D4. Przerwanie z częściowym wynikiem

`UploadOutcome` dostaje pole `interrupted: Option<ServiceError>`. Gdy paczka nie przejdzie, `Uploader` Club Log zwraca wyniki paczek już przyjętych i błąd w `interrupted`, zamiast samego `Err`.

`App` najpierw zapisuje stan „wysłane” dla przyjętych QSO, potem kończy działanie serwisu tym błędem. `AuthRejected` blokuje więc serwis jak dotąd. Raport nie wylicza QSO bez wyniku jako odrzuconych, tylko podaje ich liczbę jako niewysłane. Inne serwisy dalej zwracają `interrupted: None`.

### D5. Token testowy

Club Log z tokenem testowym sprawdza QSO i niczego nie zapisuje, a każdy wynik ma `test_mode: true` i komunikat „Test mode: parameters ok, nothing stored.”. Program traktuje taki wynik jak odrzucenie z tym komunikatem: QSO zostaje „do wysłania”, a raport pokazuje komunikat Club Log przy każdym QSO. Dzięki temu próba z tokenem testowym na prawdziwym logu nic nie psuje.

### D6. Transport w testach

Wspólny klient HTTP (`services::client`) przyjmuje tylko HTTPS, więc testy nie używają lokalnego serwera. Wysyłka przechodzi przez trait `Transport` (zapytanie z tokenem i treścią → kod HTTP, `Retry-After`, treść). Program używa transportu HTTPS, a testy atrapy z próbkami odpowiedzi. Osobny test buduje zapytanie HTTP i sprawdza adres oraz nagłówki bez wysyłania.

### D7. Zmiana znaku stacji w Profilu QSO

Gdy edycja profilu zmienia znak stacji (porównanie bez wielkości liter i spacji na brzegach), magazyn w tej samej transakcji co zapis profilu ustawia `clublog_qso_upload_status = 'M'` w QSO profilu, które:
- dziedziczą znak z profilu (`qso.station_call IS NULL`),
- mają stan Club Log „wysłane” (`Y`).

Data wysłania zostaje. QSO z własnym znakiem stacji, QSO „nie wysyłać” i QSO jeszcze niewysłane się nie zmieniają. Inne pola stacji profilu (lokator, moc, sprzęt) nie ustawiają `M`: Club Log ich nie dostaje (D2).

`Logbook::edit_profile` zwraca liczbę QSO dziedziczących zmieniane pola, jak dotąd, i liczbę oznaczonych `M`. Aplikacja dodaje wpis INFO tylko do Dziennika, po angielsku: `Club Log: <n> QSO(s) marked as modified after the station callsign changed in QSO Profile "<nazwa>"`.

Przy następnej wysyłce QSO z `M` trafią do logu nowego znaku (D8). Wersje w logu starego znaku zostają w Club Log; ich usuwanie to osobna zmiana.

Przywrócenie danych profilu (usunięcie nadpisań w QSO) też może zmienić znak stacji QSO, ale nie ustawia `M`. Ta zmiana dotyczy tylko edycji znaku w profilu.

### D8. Znak stacji QSO wyznacza log Club Log

Ustawienia Club Log mają tylko przełącznik i token. Token obejmuje całe konto Club Log, a każdy znak na koncie ma osobny log. Program:
- wybiera wszystkie oczekujące QSO, bez filtra znaku konta: `Logbook::pending_uploads` dostaje `None` zamiast znaku i liczy osobno QSO bez znaku stacji;
- w polu `call` każdego QSO paczki wysyła efektywny znak stacji QSO (nadpisanie w QSO albo znak z Profilu QSO), wielkimi literami. Jedna paczka może więc zawierać QSO różnych znaków;
- QSO bez znaku stacji pomija i podaje ich liczbę w raporcie.

Znak, którego nie ma na koncie, Club Log odrzuca dla każdego takiego QSO z komunikatem „That callsign is not on this account.” (próbka `batch-wrong-call.json`). QSO zostaje „do wysłania”, a raport podaje przyczynę. Po dodaniu znaku w Club Log następna wysyłka je dostarczy.

`SP9ABC/P` i `SP9ABC` to dla Club Log różne logi. Program nie łączy znaków: QSO z `/P` wymaga znaku `SP9ABC/P` na koncie Club Log. Zgodne z zasadą Club Log, że log ma zawierać tylko QSO swojego znaku.

*Alternatywa:* znak logu w Ustawieniach i wysyłka tylko QSO z tym znakiem (pierwsza wersja). Odrzucona: QSO innych znaków nie dało się wysłać, a zmiana znaku w profilu wymagała zmiany Ustawień.

## Risks / Trade-offs

- [QSO zmienione po wysłaniu w znaku, czasie albo paśmie Club Log zapisze jako nowe, a stara wersja zostanie] → Opisane w pomocy sekcji Club Log. Usuwanie z Club Log to osobna przyszła zmiana; REST API zwraca `qsoid`, którego ta zmiana nie zapisuje.
- [Schemat OpenAPI nie opisuje treści odpowiedzi] → Kształt odpowiedzi wzięty z próbek zapisanych tokenem testowym. Odpowiedzi normalnego tokenu sprawdzi zadanie 4.2.
- [Znak stacji spoza konta Club Log (np. nowy `/P`) daje odrzucenie każdego jego QSO przy każdej wysyłce] → Raport podaje przyczynę z Club Log, a pomoc sekcji mówi, że każdy znak trzeba dodać do konta Club Log.
- [Limit 60 zapytań na minutę] → Paczki idą kolejno, jedna na raz. 6000 QSO to 60 paczek; przy 429 wysyłka kończy się błędem z czasem oczekiwania, a przyjęte paczki zostają zapisane.

## Migration Plan

Nie dotyczy.
