# Projekt

## Kontekst

`adif::to_qso` zbiera pola stacji z rekordu w `NewQso::overrides` (`StationValues`, wartości już znormalizowane: pola znaku, lokatora i referencji wielkimi literami). `Logbook::save_logged_adif` sprawdza istnienie profilu i zapisuje te nadpisania bez zmian. Widok `qso_effective` łączy nadpisania z profilem przez `COALESCE`, więc puste pole QSO oznacza dziedziczenie.

## Cele i zakres

**Cele:** nadpisanie w QSO z WSJT-X tylko dla pól stacji różnych od profilu z chwili odbioru.

**Poza zakresem:** import pliku ADIF, ręczny zapis QSO, zmiana już zapisanych QSO.

## Decyzje

1. **Miejsce porównania.** `save_logged_adif` po odczycie profilu (już wykonywanym przy sprawdzaniu jego istnienia) usuwa z nadpisań kolumny, których wartość jest równa wartości profilu. Porównanie odbywa się na wartościach znormalizowanych przez `StationValues`, więc `sp9xyz` i `SP9XYZ` w polach pisanych wielkimi literami są zgodne. Teksty bez normalizacji (np. `MY_CITY`) porównujemy po usunięciu spacji z brzegów, z rozróżnieniem wielkości liter. Liczby całkowite porównujemy dokładnie, a rzeczywiste (`MY_LAT`, `MY_LON`, `MY_ALTITUDE`) z tolerancją 1e-6, żeby zapis tej samej współrzędnej w formacie ADIF nie dawał różnicy z zaokrągleń.
2. **Pole nieobecne w profilu.** Zostaje nadpisaniem, bo inaczej informacja z WSJT-X by przepadła.
3. **Bez profilu.** Wszystkie pola z rekordu zostają w QSO, jak dotąd.
4. **Profil z chwili zapisu.** Porównanie używa bieżących wartości profilu wskazanego przy odbiorze komunikatu; polecenia usługi są wykonywane po kolei, więc zmiana profilu przed zapisem jest uwzględniona.
5. **Ostrzeżenie w dzienniku.** Ostrzeżenie jest wpisem WARN ze źródłem `wsjtx` w dzienniku programu ze zmiany `add-app-log` (`applog::warn`), więc trafia na konsolę i do okna Dziennik; ta zmiana wymaga wcześniejszego wdrożenia `add-app-log`. Rdzeń nie ma tekstów dla użytkownika, więc nie wypisuje ostrzeżenia sam: wynik `save_logged_adif` (zapisane QSO) ma już listę nadpisanych kolumn (`Qso::overridden`) i wartości efektywne. Aplikacja po odpowiedzi `Reply::LoggedAdif(Some(qso))` z profilem i niepustą listą nadpisań składa ostrzeżenie: znak, czas QSO, nazwa profilu oraz dla każdego pola nazwa ADIF, wartość z WSJT-X i wartość z profilu (albo „brak”, gdy profil jej nie ma), np. `QSO z JA1ABC 2026-12-18T12:34:45Z, profil "Dom": MY_GRIDSQUARE=JO90AB (profil: JO90)`. Wartość profilu pochodzi z listy profili otwartego logu. QSO bez profilu nie daje ostrzeżenia, bo niczego nie nadpisuje. Ostrzeżenie nie trafia do paska stanu: okno programu pokazuje jak dotąd komunikat o zapisaniu QSO.

## Ryzyka i kompromisy

- Pola dziedziczone zmienią się w QSO po późniejszej edycji profilu. Tak samo działają QSO zapisane ręcznie, a edycja profilu z QSO pyta o potwierdzenie.
