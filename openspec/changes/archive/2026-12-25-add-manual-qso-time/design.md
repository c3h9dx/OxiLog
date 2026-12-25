# Design

## Context

- `Logbook::save_qso` nadaje `qso_time` z `now_utc()`. Formularz (`Entry`) nie zna czasu.
- `App::submit_qso` liczy pogodę kosmiczną przez `qso_solar(call, now_utc(), …)`. Ta funkcja przyjmuje dowolny czas i dla każdej wartości osobno sprawdza jej ważność, więc już dziś daje puste pola dla starych QSO z WSJT-X.
- Zapis, Esc i spot czyszczą formularz przez `Entry::clear_contact`. Otwarcie logu tworzy nowy `Entry`.
- `NewQso` powstaje w kilkudziesięciu miejscach, głównie w testach, a `Request::SaveQso` w kilku.

## Goals / Non-Goals

**Goals:**
- Zapis bez ręcznego czasu bez żadnej zmiany w działaniu.

**Non-Goals:**
- Wspólny edytor czasu dla New QSO i Edycji QSO. Edycja QSO zostaje przy jednym polu `RRRR-MM-DDTGG:MM:SSZ`.

## Decisions

### D1. Czas jako osobny argument zapisu

`Request::SaveQso` dostaje obok `NewQso` opcjonalny czas, a `Logbook` metodę zapisu z tym czasem. `save_qso(qso)` zostaje i oznacza „teraz”.

Odrzucone: pole czasu w `NewQso`. Ten typ opisuje dane łączności bez czasu, jest też częścią zapisanego rekordu, który ma już `qso_time`, więc czas byłby w dwóch miejscach.

### D2. Sprawdzenie czasu

Formularz składa datę `RRRR-MM-DD` i czas `GG:MM` albo `GG:MM:SS` w `RRRR-MM-DDTGG:MM:SSZ`; brak sekund to `:00`. Rdzeń sprawdza `is_utc` i odrzuca czas późniejszy niż bieżący o więcej niż 5 minut, z nowym `Invalid::InFuture`. Sprawdzenie jest w rdzeniu, więc obowiązuje niezależnie od formularza.

Przyszły czas to prawie zawsze pomyłka, np. czas lokalny zamiast UTC. Tolerancja jest potrzebna, gdy zegar komputera się spóźnia. Dolnej granicy nie ma, bo stare logi papierowe są poprawnym źródłem.

### D3. Stan formularza

`Entry` przechowuje opcjonalny ręczny czas jako dwa teksty: datę i czas. Brak wartości to „Czas teraz”. `clear_contact` go nie rusza, więc zostaje po zapisie, Esc i spocie. Nie trafia do ustawień ani do logu, więc nowe otwarcie logu zaczyna od „Czas teraz”.

Wyłączenie przełącznika wpisuje bieżącą datę i czas z sekundami `00`. Ponowne włączenie usuwa ręczny czas.

### D4. Układ Contest

`submit_qso` pomija ręczny czas przy aktywnym układzie Contest, tak samo jak moc i propagację. Wartość zostaje w formularzu i obowiązuje po powrocie do Standard, gdzie jest widoczna i wyróżniona.

### D5. Wygląd

```
Profil QSO [Dom            v]
[x] Czas teraz   2026-12-25 14:32:10 UTC
Znak [      ]  Częst. [     ]  ...

Profil QSO [Dom            v]
[ ] Czas teraz   [2026-12-20] [18:45   ] UTC  Ręczny czas QSO
Znak [      ]  Częst. [     ]  ...
```

Wiersz jest nad znakiem, więc Tab od znaku działa jak dotąd, a Shift+Tab prowadzi do pól czasu. Przy ręcznym czasie obok pól jest tekst w kolorze ostrzeżenia, a nie sama barwa. Pole, które uniemożliwiło zapis, ma czerwoną ramkę do następnej zmiany.

### D6. Pogoda kosmiczna i Dziennik

`qso_solar` dostaje czas, z którym QSO zostanie zapisane. Udany zapis z ręcznym czasem dodaje wpis INFO `QSO with DL1ABC saved with manual time 2026-12-20T18:45:00Z`. Odrzucony zapis trafia na pasek stanu i do Dziennika jako ERROR, jak inne błędy zapisu.

### D7. Pogoda kosmiczna po zmianie czasu w Edycji QSO

`QsoEdit` dostaje SFI, K i A ważne w nowym czasie, wyliczone w aplikacji przez `SpaceWeather::for_qso`. Decyduje rdzeń, bo zna czas QSO sprzed edycji z bazy. Przy zmienionym czasie dla każdej wartości osobno:

1. jest ważna wartość dla nowego czasu: zapisuje ją, także w miejsce starej;
2. nie ma jej, a zmiana czasu w dowolną stronę jest większa niż okres odświeżania: usuwa starą;
3. w pozostałych przypadkach: zostawia starą.

Okresy odświeżania to 3 h dla K oraz 24 h dla A i SFI, czyli okresy, z których pochodzą wartości, a nie odstęp pobierania danych (15 minut). SFI jest mierzone kilka razy na dobę, ale z nocną przerwą ok. 19 h, więc liczy się jako wartość dobowa.

Bez zmiany czasu wartości zostają, nawet gdy są dostępne nowsze. Zmieniona wartość usuwa z pól dodatkowych to samo pole ADIF, jak przy propagacji. Zmianę wartości opisuje wpis INFO, bo edycja może usunąć dane.

## Risks / Trade-offs

- [Kilka małych zmian czasu z rzędu, każda poniżej okresu] → Stara wartość zostaje, choć łączna zmiana jest większa. QSO nie przechowuje czasu, dla którego wartość ustalono.

- [Operator zapomni o ręcznym czasie i zapisze bieżące QSO ze starym] → Stałe ostrzeżenie w formularzu i „Czas teraz” po otwarciu logu. Taki QSO można poprawić w Edycji QSO.
- [Radio podaje bieżącą częstotliwość, a QSO jest stare] → Bez zmian: pole częstotliwości jest edytowalne i ręczny wpis przetrwa odczyty bez zmiany w radiu.
- [Stare QSO dostanie bieżący Profil QSO i operatora] → Tak samo jak dziś; profil wybiera się w tym samym oknie.
