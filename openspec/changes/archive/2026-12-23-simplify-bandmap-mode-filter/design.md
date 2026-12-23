# Design

## Context

- `BandMapSettings::mode_filter` to tekst: pusty, `PHONE`, `DIGITAL` albo nazwa emisji. `Settings::band_map_filter` sprawdza, czy wartość jest na liście złożonej z karty Emisje i emisji zawodów.
- `bandmap::mode_fits` ma osobne reguły dla grup, wstęg, podtrybów i DIGI. Korzystają z niego skala i skok po stacjach.
- `band::mode_group` dzieli emisje na CW, fonię i cyfrowe. Tabela QRG daje spotom CW, DIGI albo SSB, czyli zawsze dokładną grupę.

## Goals / Non-Goals

**Goals:** filtr tak dokładny jak dane w spotach; jedna reguła dopasowania.

**Non-Goals:** filtr emisji w oknie Cluster; wybór kilku grup naraz; usunięcie karty Emisje; zmiana ustalania emisji spotu.

## Decisions

### D1. Cztery pozycje, z „Wszystkie emisje”

Operator prosił o CW, DIGI i PHONE. Pozycja „Wszystkie emisje” zostaje, bo bez niej nie dałoby się wyłączyć filtra, a jest też wartością domyślną. Nazwy grup są stałe w obu językach, a DIGI jest tą samą nazwą, którą pokazuje Cluster.

Alternatywa: trzy niezależne przełączniki. Dają też np. „CW i DIGI”, ale zajmują miejsce w wąskim oknie i komplikują ustawianie filtra z New QSO.

### D2. Dopasowanie przez `mode_group`

`mode_fits` porównuje grupę spotu z grupą filtra. Reguły dla wstęg, podtrybów i DIGI znikają, bo wszystkie wynikają z grupy. Spot bez emisji (pasma spoza tabeli QRG) nadal pasuje zawsze.

### D3. Zapis

Pole w pliku ustawień zostaje tekstem: pusty, `CW`, `DIGITAL`, `PHONE`. Każda inna wartość oznacza wszystkie emisje, więc plik z dawnym `RTTY` albo `SSB` wczytuje się bez błędu i bez utraty innych ustawień.

### D4. New QSO ustawia grupę

`choose_contest_mode` zapisuje w filtrze grupę wybranej emisji. Lista nie zależy już od zawodów, więc czyszczenie filtra po zmianie zawodów i po odznaczeniu emisji na karcie jest zbędne i znika.

### D5. Karta Emisje zostaje

Traci jedno z dwóch zastosowań. Drugie to lista New QSO w zawodach bez podanych emisji. Żadna definicja z pakietu taka nie jest, ale użytkownik może mieć własną. Opis na karcie i README podają nowy zasięg.

## Risks / Trade-offs

- [Nie da się już pokazać samego RTTY w zawodach RTTY] → Spoty RTTY bez komentarza i tak były nie do odróżnienia od innych cyfrowych.
- [Stacja SSB na 7074–7077 kHz bez komentarza zniknie przy PHONE] → Ograniczenie z `add-band-segments`, opisane w README.
- [Wymagania z `add-band-segments` nie są jeszcze w głównych specyfikacjach] → Najpierw archiwizacja `add-band-segments`, potem tej zmiany.
