# Próbki odpowiedzi Club Log REST API

Zapisane 2026-12-20 z `POST https://clublog.org/api/v1/qso/batch` (OpenAPI „Club Log API” 2.0), tokenem w trybie testowym, który sprawdza QSO i niczego nie zapisuje. Bez tokenu i bez danych konta.

- `batch-test-mode.json`: HTTP 200, jedno poprawne QSO (`created`, `test_mode`) i jedno odrzucone (częstotliwość spoza pasma).
- `batch-wrong-call.json`: HTTP 200, znak logu spoza konta tokenu daje wynik `rejected` w paczce, nie kod 403.
- `unauthorized.json`: HTTP 401 przy złym tokenie.
- `empty-batch.json`: HTTP 422 przy pustej paczce.

Wyniki przychodzą w kolejności wysłanych QSO, bez numeru pozycji. Odpowiedzi z normalnym tokenem (`created` z `qsoid`, `updated`, `duplicate`) i błędu 429 nie dało się zapisać tokenem testowym. Testy budują je według dokumentacji: ten sam kształt `results` bez `test_mode` i `error` z nagłówkiem `Retry-After`.
