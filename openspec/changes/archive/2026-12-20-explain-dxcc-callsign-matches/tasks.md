# Tasks

## 1. Rozpoznawanie znaków

- [x] 1.1 Zachować rodzaj i klucz dopasowania Country Files w wyniku klasyfikatora. Użyć wspólnych wyników w podglądzie oraz w dotychczasowym API `lookup()`. Testy kopii `cty.csv` mają sprawdzić pełne krotki DXCC, kontynentu i stref dla KL7, KL7S, KL7AR, KL7AA i K2GT, a także dopasowania z `DL/SP9ABC/P`, `SP9ABC/DL` i zwykłym sufiksem `/P`.
- [x] 1.2 Zastosować wykluczenia `/MM` i `/AM` przed rozpoznaniem pełnego znaku w DXCC. Testy mają sprawdzić realny wpis RA0LQ/MM, dokładny wpis z `/AM` w danych syntetycznych i zwykłą stację łamaną. Sprawdzić również dotychczasowe rozpoznanie w CQ WW dla WAE i dokładnego RA0LQ/MM.

## 2. Podgląd i zapis

- [x] 2.1 Dodać w oknie DXCC tekst pl/en z rodzajem i kluczem dopasowania oraz podmiotem z prefiksu, gdy różni się od dokładnego wyniku. Sprawdzić w otwartym oknie przejście od KL7 do KL7S i KL7AR, zwykłe dopasowanie i znak łamany. Opisać znaczenie wiersza w README i wskazać istniejącą ścieżkę korekty w Edycji QSO.
- [x] 2.2 Przetestować powiązanie podglądu z zapisem i statystykami na tymczasowym logu. Sprawdzić, że zapis KL7AR ma krotkę 291/NA/4/7 przy zgłoszonym zbiorze, stan DXCC i WAZ czyta te pola oraz że nowe RA0LQ/MM nie tworzy trafienia do podmiotu DXCC. Sprawdzić, że uzupełnianie brakującego DXCC nie przepisuje już przypisanego lub ręcznie poprawionego QSO.

## 3. Weryfikacja integracji

- [x] 3.1 Uruchomić `cargo test --workspace` i `openspec validate explain-dxcc-callsign-matches --strict`. Na kopii logu sprawdzić ręcznie podgląd, zapis i odczyt danych po ponownym otwarciu, z lokalnym plikiem Country Files i bez sieci. Zweryfikować obowiązujący limit opóźnienia okna DXCC dla dużego logu.
