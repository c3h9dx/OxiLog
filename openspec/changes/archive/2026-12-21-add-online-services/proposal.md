# Proposal

## Why

OxiLog ma wysyłać łączności do serwisów internetowych (eQSL, Club Log, LoTW), pobierać z nich potwierdzenia i sprawdzać znaki w callbookach (QRZ.com, HamQTH). Dziś program nie może tego robić. Specyfikacja `online-data` zakazuje wysyłania danych użytkownika. Program nie umie przechowywać haseł ani kluczy, a QSO nie ma stanu wysłania do serwisów. Ta zmiana tworzy wspólny fundament, na którym kolejne zmiany dodadzą poszczególne serwisy.

## What Changes

- Nowa capability `online-services` ze wspólnymi zasadami dla wszystkich serwisów:
  - każdy serwis jest włączany osobno i domyślnie wyłączony,
  - dane użytkownika trafiają tylko do serwisu, który ich wymaga, i tylko połączeniem szyfrowanym,
  - praca odbywa się w tle,
  - jedno konto na serwis; wysyłane są tylko QSO ze znakiem stacji konta,
  - ręczne polecenia „Wyślij oczekujące” i „Pobierz potwierdzenia” w menu Log → Serwisy, ze wspólnym raportem i z zapisem w logu chwili ostatniego pobrania,
  - po odrzuceniu danych logowania program nie łączy się z serwisem do czasu zmiany danych,
  - działania serwisów trafiają do Dziennika programu bez haseł i kluczy.
- Hasła i klucze API zapisywane w pliku ustawień w postaci zaszyfrowanej. Kluczem jest losowy klucz tej kopii programu, zapisany w osobnym pliku. W interfejsie pola tych wartości są maskowane. Zastąpienie tego sejfem systemowym to osobna, późniejsza zmiana.
- **BREAKING** (ustawienie): wyłącznik „Pobieraj dane z internetu” staje się wyłącznikiem „Łącz się z internetem”. Obejmuje pobieranie zbiorów danych i wszystkie połączenia z serwisami. Pole w pliku ustawień zmienia nazwę bez przenoszenia starej wartości, bo przed wersją 1.0.0 program nie zapewnia zgodności wstecz.
- Wymaganie „Zapytania bez danych użytkownika” obowiązuje odtąd tylko pobieranie zbiorów danych (CTY, pogoda kosmiczna). Serwisy podlegają zasadom `online-services`.
- QSO dostaje stan wysłania do LoTW, eQSL i Club Log, z datą. Stan można edytować w Edycji QSO. Zmiana pól łączności w QSO już wysłanym do Club Log oznacza je jako zmienione po wysłaniu.
- Import i eksport ADIF obsługują pola `LOTW_QSL_SENT`, `LOTW_QSLSDATE`, `EQSL_QSL_SENT`, `EQSL_QSLSDATE`, `CLUBLOG_QSO_UPLOAD_STATUS` i `CLUBLOG_QSO_UPLOAD_DATE` jako pola QSO, a nie jako pola dodatkowe.
- Poza zakresem tej zmiany (osobne, kolejne zmiany):
  - callbook QRZ.com i HamQTH (z polami imienia i QTH w QSO),
  - wysyłka i pobieranie w eQSL,
  - wysyłka do Club Log,
  - LoTW (pobieranie i podpis przez tqsllib),
  - sejf systemowy na hasła,
  - karta „Serwisy” w Ustawieniach, którą doda pierwsza zmiana z konkretnym serwisem.

## Capabilities

### New Capabilities
- `online-services`: wspólne zasady połączeń z serwisami internetowymi wymagającymi danych użytkownika (wysyłka QSO, pobieranie potwierdzeń, callbooki): włączanie, konto serwisu, przechowywanie danych logowania, bezpieczeństwo połączeń, praca w tle, wysyłka oczekujących QSO z raportem, pobieranie potwierdzeń, obsługa błędów i wpisy w Dzienniku.

### Modified Capabilities
- `online-data`: wyłącznik obejmuje wszystkie połączenia z internetem i dostaje nową nazwę. Zakaz wysyłania danych użytkownika zostaje zawężony do pobierania zbiorów danych.
- `app-settings`: nowa nazwa wyłącznika w opisie ustawień lokalnych. Plik ustawień przechowuje hasła i klucze w postaci zaszyfrowanej.
- `qsl-confirmations`: stan wysłania QSO do LoTW, eQSL i Club Log, jego edycja i oznaczanie zmian po wysłaniu.
- `adif-exchange`: odwzorowanie i eksport pól stanu wysłania oraz potwierdzeń.

## Impact

- `crates/core`:
  - nowe kolumny `qso` (`lotw_qsl_sent`, `lotw_qslsdate`, `eqsl_qsl_sent`, `eqsl_qslsdate`, `clublog_qso_upload_status`, `clublog_qso_upload_date`) dopisane do istniejącego schematu (`0001_init.sql`, widok w `0008_adif_extra.sql`), bez nowej migracji; istniejące logi deweloperskie trzeba utworzyć od nowa,
  - tabela `service_sync` (chwila ostatniego pobrania potwierdzeń) w `0001_init.sql`,
  - `model.rs`, `store.rs`, `logbook.rs` (edycja i oznaczanie `M`, wybór QSO do wysłania, zapis wyniku wysyłki),
  - `adif/map.rs` (import i eksport).
- `crates/app`:
  - `settings.rs` i `store.rs` (wyłącznik, zaszyfrowane wartości),
  - nowy moduł sekretów (klucz kopii programu, szyfrowanie),
  - nowy moduł `services.rs` (szkielet, wysyłka, raport, pobieranie),
  - `online.rs` (wyłącznik), `ui.rs` (Edycja QSO, maskowane pole, raport wysyłki), `menubar.rs` i `menu_macos.rs` (Log → Serwisy), `locales/*.ftl`.
- Nowe zależności: crate AEAD (ChaCha20-Poly1305) i generator liczb losowych z systemu.
- Dziennik programu: nowe wpisy o kluczu kopii programu i o blokadzie połączeń wyłącznikiem.
