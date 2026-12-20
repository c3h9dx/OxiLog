# Tasks

## 1. Stan i zdarzenia okna Operator

- [x] 1.1 Dodać stan wyróżnienia i wspólną kolejność opcji widoku. Zweryfikować testami pierwszy ruch w obu kierunkach, brak zawijania, pustą listę, opcję „brak operatora” oraz reakcję na zmianę listy lub zamknięcie dialogu.
- [x] 1.2 Podłączyć skróty z modyfikatorem właściwym systemowi i Enter do istniejącej ścieżki zmiany operatora. Sprawdzić testami, że wyróżnienie zachowuje aktywnego operatora do zatwierdzenia, Enter nadaje priorytet wyróżnieniu także przy fokusie w polu, a edycja pola przywraca zatwierdzanie znaku. Sprawdzić jedno żądanie przy powtórzeniu Entera, ponowienie po błędzie, pustą wartość i ignorowanie skrótów Operatora w drugim oknie.

## 2. Widok i weryfikacja integracji

- [x] 2.1 Dodać widoczne wyróżnienie oraz przewijanie listy do bieżącej pozycji. Sprawdzić przy długiej liście, że wiersz pozostaje widoczny, pole nowego znaku jest dostępne i przyciski dalej wybierają właściwy znak.
- [x] 2.2 Wykonać `cargo test --workspace` i `openspec validate operator-picker-keyboard --strict`. Sprawdzić w uruchomionym HLog dialog otwierany przy starcie multi-op i przy zmianie operatora, w obu układach okien oraz z modyfikatorem danej platformy. Zweryfikować, że Enter w aktywnym dialogu nie otwiera spotu ani nie zatwierdza formularza QSO pod dialogiem.
