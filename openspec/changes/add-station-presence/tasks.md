# Tasks

## 1. Pakiet i stan zespołu (D1, D3, D4)

- [ ] 1.1 Typ pakietu obecności z zapisem i odczytem JSON (`serde_json`), `instance` losowany przy starcie, wyznaczanie zespołu. Weryfikacja: testy: pakiet ma dokładnie pola z D1 (porównanie z przykładem), „Pakiet bez radia”, pakiet z `v: 2` i dodatkowym polem przyjęty, pakiet bez wymaganych pól i nie-JSON pominięte, nazwa zespołu porównywana bez wielkości liter i spacji na brzegach, pusta nazwa → identyfikator logu.
- [ ] 1.2 Stan stanowisk zespołu: przyjmowanie pakietów, pomijanie własnej kopii, innego zespołu i `seq` nie większego niż ostatni, wygasanie po 15 s. Weryfikacja: testy z wstrzykniętym czasem: „Inny zespół w tej samej sieci”, „Wspólny plik logu”, „Zamknięcie programu na innym stanowisku”, restart kopii (nowy `instance`, `seq` od 0) przyjęty od razu.

## 2. Sieć (D2)

- [ ] 2.1 Ogłaszanie i szukanie stanowisk przez moduł mDNS z `add-log-sync-network`, z pominięciem własnej kopii i innych zespołów. Weryfikacja: testy treści ogłoszenia (bez operatora i częstotliwości), ponownego ogłoszenia po zmianie zespołu i „Błąd mDNS” z wpisem WARN.
- [ ] 2.2 Gniazdo UDP kopii z innym portem, gdy ustawiony jest zajęty, wysyłanie do odbiorców z D2 przy zmianie i co 5 s, odbiór jako zadanie tokio; wyłączenie zamyka gniazdo. Weryfikacja: test integracyjny: dwie instancje usługi na jednym komputerze, z tym samym ustawionym portem, widzą się nawzajem; test, że adres znany jednej stronie wystarcza obu; „Zmiana częstotliwości” (pakiet od razu) i „Bez zmian” (≥ 2 pakiety w 12 s); po wyłączeniu brak pakietów.
- [ ] 2.3 Lista adresów z kontrolą poprawności. Weryfikacja: testy: poprawne `10.8.0.5` i `10.8.0.5:12080`, odrzucenie `10.8.0` z nazwą pola; test wysyłki pod adres z listy (odbiornik na innym porcie lokalnym).

## 3. Ustawienia, Band Map, paczka (station-presence, band-map)

- [ ] 3.1 Pola na karcie Stanowisko (włączenie, nazwa zespołu, port, adresy), działanie od razu, używany port, stan wykrywania i podpowiedź, gdy nie widać żadnego stanowiska; tłumaczenia pl i en. Weryfikacja: test odczytu starego `settings.ron` bez pól; ręcznie scenariusz „Włączenie obecności” z dwiema kopiami na jednym komputerze, na wspólnych ustawieniach.
- [ ] 3.2 Stanowiska zespołu po lewej stronie Band Mapy (`layout_labels`), bez własnego stanowiska i stanowisk z innych pasm. Weryfikacja: ręcznie z dwiema kopiami i `rigctld -m 1` dla każdej: scenariusze „Drugie stanowisko na tym samym paśmie” i „Stanowisko na innym paśmie”; zrzut ekranu w opisie przeglądu.
- [ ] 3.3 `NSLocalNetworkUsageDescription` w paczce macOS (D5). Weryfikacja: `plutil -p OxiLog.app/Contents/Info.plist` pokazuje opis; ręcznie scenariusz „Pierwsze włączenie na macOS” na paczce.
- [ ] 3.4 Sprawdzenie całości: dwa komputery w jednej sieci (jeśli użytkownik ma drugi; w przeciwnym razie dwie kopie na jednym), stanowisko przez listę adresów, bezczynność procesora przy wyłączonej obecności (0 ms w 10 s) i przy włączonej (tylko heartbeat). README: obecność stanowisk, port, zapory, zgoda „Sieć lokalna”. Weryfikacja: wyniki w opisie przeglądu; `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` bez błędów.

## Workflow follow-up

- Wymiana obecności przez PostgreSQL (LISTEN/NOTIFY) w zmianie o logu rozproszonym, z tym samym formatem pakietu.
- Zapory na Windows i Linuksie sprawdzane w add-platforms.
- Wdrożyć po `add-log-sync-network` (moduł mDNS i jego próba na trzech systemach).
