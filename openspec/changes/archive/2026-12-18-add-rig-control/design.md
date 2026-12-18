# Design

## Context

- New QSO trzyma pola jako tekst w `state::Entry` (`freq_khz`, `band`, `mode`); po zapisie QSO częstotliwość, pasmo i emisja zostają (`clear_contact`).
- Pasmo wpisuje się dziś ręcznie; w rdzeniu nie ma tabeli pasm.
- Aplikacja ma kanał wybudzeń (futures mpsc) i subskrypcje iced; usługi w tle nie mogą powodować stałego przerysowywania (bezczynność procesora).
- Pasek stanu rysuje `ui::status_bar` (backend, profil, operator, liczba QSO, stanowisko).
- `add-space-weather` wprowadza wzór usługi w tle (zadanie tokio + komunikaty do aplikacji); ta zmiana go powtarza dla TCP.
- Specyfikacja: `specs/rig-control/spec.md`.

## Goals / Non-Goals

**Goals:**
- Klient `rigctld` niezależny od UI, testowalny na udawanym serwerze TCP w testach.
- Jedno źródło prawdy o „bieżącej częstotliwości operatora” w stanie aplikacji, z którego skorzystają Band Map i obecność stanowisk.
- Interfejs przerysowuje się tylko wtedy, gdy wartość z radia się zmieniła.

**Non-Goals:**
- Bezpośrednie protokoły producentów (CI-V, CAT Yaesu/Kenwood) i biblioteka Hamlib linkowana do programu.
- Split, VFO B, filtr, moc, S-metr.
- Kilka radiotelefonów naraz.

## Decisions

### D1. Protokół: tekstowy `rigctld` po TCP, tryb rozszerzony wyłączony

Polecenia krótkie, jedno na linię:
- `f\n` → częstotliwość w Hz (`14025000\n`);
- `m\n` → emisja i szerokość (`CW\n500\n`);
- `F 14025000\n` → `RPRT 0\n`;
- `M USB 0\n` → `RPRT 0\n` (0 = szerokość domyślna radia).

Błędy w postaci `RPRT -n`. Każde polecenie ma limit odpowiedzi 1 s; przekroczenie albo zerwane połączenie oznacza utratę połączenia.

- Alternatywa: linkowanie `libhamlib` (FFI). Odrzucona: zależność natywna na trzech systemach, licencja LGPL przy statycznym linkowaniu, a `rigctld` daje to samo przez TCP.

### D2. Zadanie radia: pętla odczytu, kolejka poleceń, ponowne łączenie

Jedno zadanie tokio na połączenie:
- co `poll_ms` wysyła `f` i `m`; wynik porównuje z poprzednim i tylko przy zmianie wysyła do aplikacji `RigEvent::State { freq_hz, mode }`;
- polecenia przestrojenia z aplikacji (`RigCommand::Tune { freq_hz, mode }`) idą przez kanał i są wysyłane przed kolejnym odczytem;
- po błędzie: `RigEvent::Disconnected`, potem próby co 2, 4, 8 i 10 s (stale 10 s);
- zmiana ustawień karty Radio kończy zadanie i uruchamia nowe.

Częsty odczyt budzi zadanie sieciowe, ale nie pętlę iced: komunikat do aplikacji idzie tylko przy zmianie.

### D3. Pola New QSO a radio: „ostatnia wartość z radia”

Aplikacja pamięta ostatnią częstotliwość i emisję z radia. Gdy nadchodzi `State`, które różni się od ostatniego dla danej wartości, program nadpisuje odpowiednie pole New QSO (częstotliwość i pasmo razem). Ręczna zmiana pola nic nie zmienia w radiu i jest nadpisana dopiero przy następnej zmianie w radiu. Kolejne odczyty z tą samą wartością są ignorowane, więc ręczny wpis przetrwa (wymaganie „Ręczna zmiana pól przy połączonym radiu”).

### D4. Pasmo z częstotliwości i emisja Hamlib w rdzeniu

- `band_for_freq(hz) -> Option<&'static str>`: zakresy pasm ADIF (od 2190M do 70CM, w tym 60M według ADIF). Poza zakresami: brak pasma, pole pasma zostaje puste.
- `log_mode_for_hamlib(&str) -> Option<&'static str>`: tabela z wymagania „Emisja z radia”; `None` dla emisji cyfrowych i nieznanych (pole emisji bez zmian).
- Odwrotnie przy przestrajaniu: SSB → USB powyżej 10 MHz, LSB poniżej (zwyczaj krótkofalarski; 60M: USB), CW → CW, RTTY → RTTY, AM → AM, FM → FM; FT8 i inne cyfrowe → PKTUSB.

### D5. Ustawienia i pasek stanu

`Settings.rig: RigSettings { enabled: false, host: "localhost", port: 4532, poll_ms: 500 }` z `#[serde(default)]`. Karta Radio: przełącznik, pola adresu, portu i odstępu (suwak albo pole liczbowe 250–2000). Pasek stanu dostaje element „Radio: 14 025,0 kHz” albo „Radio: brak połączenia”, czytany przez VoiceOver jak pozostałe.

## Risks / Trade-offs

- [HLog i program cyfrowy (np. WSJT-X) chcą sterować tym samym radiem] → Oba łączą się z tym samym `rigctld`, który obsługuje kilku klientów; README opisuje taką konfigurację i zaleca aktualną wersję Hamlib.
- [Odczyt co 500 ms obciąża starsze radia z wolnym CAT] → Odstęp do 2000 ms na karcie Radio.
- [Różne radiotelefony zwracają nieoczekiwane emisje] → Nieznana emisja nie zmienia pola; test tabeli odwzorowań.
- [Pasmo puste przy częstotliwościach poza pasmami (np. odbiór nasłuchowy)] → Zapis QSO wymaga pasma albo częstotliwości; częstotliwość jest zawsze ustawiona, więc zapis działa.

## Open Questions

Brak.
