# Projekt

## Kontekst

`App::toggle_contest` odświeża katalog RON i otwiera okno wyboru. `ContestSession` zapamiętuje klucz definicji, UUID profilu zawodów i UUID wcześniej aktywnego profilu. Kluczem katalogu jest nazwa pliku bez rozszerzenia, a wartość ADIF znajduje się w `Definition.contest_id`. Katalog dopuszcza pliki o różnych nazwach z tym samym identyfikatorem ADIF.

## Cele i zakres

Zmiana dotyczy przełączania ze Standard na Contest oraz wyboru profilu w oknie „Zawody”. Wykorzystuje istniejące definicje, pola profilu i zapis sesji.

## Decyzje

1. **Dopasowanie po wartości ADIF.** Po odświeżeniu katalogu odczytać `contest_id` aktywnego profilu i porównać go z wartościami `Definition.contest_id`. Porównanie bez rozróżniania wielkości liter odpowiada obecnemu porządkowaniu profili. Wynik jednoznacznego dopasowania dostarcza klucz pliku potrzebny do zapisu sesji.
2. **Wspólne wejście w sesję.** Wykorzystać ścieżkę potwierdzenia profilu w `update_contest` dla wyboru automatycznego i ręcznego. Dzięki niej zapamiętanie sesji, ustawienie filtru logu i wczytanie QSO profilu następują w tej samej kolejności. Przy wyborze automatycznym profil zawodów i poprzedni profil mają ten sam UUID, więc wyjście z trybu Contest przywraca ten sam profil.
3. **Jedna reguła dostępności profilu.** Zastosować to samo porównanie w liście w `contest_picker_view`, przy sprawdzaniu zapamiętanego profilu po zmianie definicji i przy zatwierdzeniu wyboru. Profile sortować po nazwie. Utworzenie profilu korzysta z istniejącej ścieżki, która zapisuje w profilu identyfikator wybranej definicji.

## Ryzyka i przypadki brzegowe

- Brak pasującej definicji lub kilka wyników prowadzi do ręcznego wyboru. Błędy odczytu plików i brak definicji obsługuje istniejące okno.
- Profil może zniknąć lub zmienić identyfikator w trakcie wyboru. Sprawdzenie przed zatwierdzeniem chroni przed zapisaniem niedopasowanej sesji na podstawie nieaktualnego zaznaczenia.
