# Zadania

## 1. Pasek menu na Windows i Linuksie

- [x] 1.1 Dodać klucz `menu-contest` („Contest” w PL i EN), menu Contest w `MENUS` w kolejności Log, Operator, Contest, Dyplomy, Okno, Ustawienia, Pomoc i wybór pozycji menu po kluczu tytułu zamiast indeksu. Przenieść „Przełącz tryb Standard / Contest” (Ctrl+L) do menu Contest, a „Dziennik” ze znacznikiem do menu Pomoc pod „O programie OxiLog”. Testem sprawdzić kolejność menu po angielsku, brak obu pozycji w menu Okno, aktywność Dziennika bez logu i nieaktywny przełącznik bez logu; poprawić istniejące testy korzystające z indeksów menu.

## 2. Menu systemowe macOS

- [x] 2.1 Zbudować podmenu Contest (z przełącznikiem i Cmd+L) oraz Pomoc (z Dziennikiem ze znacznikiem) w kolejności OxiLog, Log, Operator, Contest, Dyplomy, Okno, Pomoc; zarejestrować Pomoc jako menu pomocy systemu i usunąć obie pozycje z menu Okno. Kolejność zapisać w jednej liście sprawdzanej testem. Na macOS sprawdzić ręcznie: znacznik Dziennika, nieaktywny przełącznik bez logu, Cmd+L i nazwy menu po zmianie języka.

## 3. Instrukcja i weryfikacja

- [x] 3.1 Zaktualizować README (Contest → Przełącz tryb Standard / Contest, Pomoc → Dziennik) i inne wzmianki o starym położeniu. Uruchomić `cargo test --workspace`, clippy i `openspec validate reorganize-help-contest-menus --strict`.
