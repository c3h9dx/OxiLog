# Zadania

## 1. Wymiana zawodnicza

- [x] 1.1 Dodać tekst roboczy dla każdego kierunku oraz składanie i odczyt grupy w kolejności z definicji, z osobną obsługą RST. Przetestować wymianę jednoskładnikową, region z numerem, nadmiarowy składnik i tekst ze spacjami.
- [x] 1.2 Podłączyć podpowiedzi z profilu, rozpoznania korespondenta i istniejącego licznika. Sprawdzić ręczną korektę, brak wartości w profilu, zmianę znaku oraz kolejny numer po udanym i odrzuconym zapisie.
- [x] 1.3 Podłączyć obie grupy do zapisu, ESM, makr i obliczania mnożnika. W teście zapisać składniki do odpowiednich pól QSO, sprawdzić wynik makra z numerem oraz reakcję na błędny składnik i dotychczasową obsługę błędu w Dzienniku. Zweryfikować scenariusze SP DX, CQ WW i IARU.
- [x] 1.4 Zapisać przez formularz QSO z grupą nadaną „MA 015” i odebraną „CA 007”. Odczytać z SQLite `SELECT stx, stx_string, srx, srx_string FROM qso WHERE id = ?` i potwierdzić wartości (15, „MA”, 7, „CA”). Sprawdzić również grupę z samym numerem oraz grupę z samą strefą liczbową i wartość NULL w niewykorzystanej kolumnie.

## 2. Formularz i klawiatura

- [x] 2.1 Ułożyć cztery wiersze w widoku Contest. Obliczyć SP, LP i km z pozycji używanych przez Mapę. Sprawdzić JO90 → JO62, przybliżony środek podmiotu DXCC i wyczyszczenie trasy po utracie pozycji.
- [x] 2.2 Wstawić dwa przyciski radiowe Run/S&P i powiązać je z istniejącymi bankami komunikatów. Sprawdzić etykiety, kliknięcia F1–F8, skrót zmiany trybu oraz ponowne kliknięcie aktywnej opcji.
- [x] 2.3 Zaimplementować cykl Tab dla widocznych pól drugiego wiersza, Shift+Tab wstecz oraz skok spacją ze znaku. Testem zdarzeń potwierdzić wpisanie „MA 001” w jednym polu, powrót Tabem do znaku i brak zapisu lub nadania CW po tych klawiszach.
- [x] 2.4 Zaktualizować etykiety PL/EN i instrukcję obsługi Contest. Sprawdzić układ w ramce i osobnym oknie, dostępność Zapisz i WPM oraz niezmienioną nawigację Standard. Uruchomić testy workspace.
