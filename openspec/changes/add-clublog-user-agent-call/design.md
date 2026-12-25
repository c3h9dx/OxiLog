# Design

## Context

Zasady Club Log (artykuł „Club Log API information for LLMs” z 2026-12-16) podają wymaganą postać `MyLogger/1.0 (XX1XXX)`, gdzie XX1XXX to znak konta, do którego należy token. Adres strony ani znak autora programu go nie zastępują.

- Wspólny klient HTTP serwisów ustawia `User-Agent` funkcją `services::user_agent()`. Używają go też eQSL, LoTW i callbooki.
- Ustawienia Club Log mają tylko przełącznik i token. Program nie zna właściciela tokenu.
- Wpisy DEBUG z zapytaniem podają wysłany `User-Agent`.

## Goals / Non-Goals

**Goals:**
- Żadne zapytanie do Club Log nie wychodzi bez znaku.
- Wpis w Dzienniku pokazuje dokładnie wysłaną wartość.

**Non-Goals:**
- Sprawdzanie w Club Log, czy znak należy do konta.
- Inne zasady API Club Log, np. parametr `since` przy zamówieniach OQRS.

## Decisions

### D1. Znak wpisuje operator

Nowe pole `callsign` w `ClubLogSettings`, zapisywane jawnie, bo znak nie jest sekretem. Program przycina odstępy i wysyła znak wielkimi literami. Pole nie ma wartości domyślnej.

Odrzucone możliwości:
- Znak stacji z QSO albo z aktywnego Profilu QSO: może to być SP9ABC/P albo znak klubowy, a token należy do osoby. Jedna paczka może też mieć QSO różnych znaków.
- Operator z sesji: przy pracy kilku operatorów nie musi być właścicielem tokenu.

### D2. Poprawny znak

Znak jest poprawny, gdy ma co najmniej 3 znaki, składa się z liter A–Z, cyfr i `/` oraz ma co najmniej jedną literę i jedną cyfrę. Dzięki temu nie wprowadzi do nagłówka nawiasów, odstępów ani znaków sterujących. Program nie sprawdza prefiksów.

### D3. Brak znaku blokuje polecenia

Konto Club Log jest kompletne, gdy ma token i poprawny znak. Tego samego warunku używa menu i sprawdzenie przed połączeniem. Ostrzeżenie bez blokady odpada, bo zapytanie bez znaku łamie zasady Club Log. Sekcja osobno wskazuje brak tokenu i brak albo błąd znaku.

### D4. Nagłówek tylko dla Club Log

Znak jest częścią danych logowania Club Log (`Credentials`), więc transport dostaje go razem z tokenem. `clublog.rs` ustawia `User-Agent` w swoim zapytaniu, co zastępuje wartość wspólnego klienta. Wartość buduje jedna funkcja, wspólna dla nagłówka i wpisów Dziennika. Wspólny klient się nie zmienia, więc inne serwisy nie dostają znaku.

### D5. Dziennik

Bez nowych wpisów. Istniejące wpisy DEBUG paczek i zamówień pokazują pełny `User-Agent`, np. `User-Agent: OxiLog/0.1.0 (SP9ABC)`. Token jest nadal ukryty.

## Risks / Trade-offs

- [Operator wpisze zły znak] → Opis pola mówi, że to znak konta Club Log, a nie znak stacji z QSO. Program nie może tego sprawdzić bez zapytania.
- [Po aktualizacji polecenia Club Log są niedostępne do czasu wpisania znaku] → Sekcja mówi, czego brakuje.
