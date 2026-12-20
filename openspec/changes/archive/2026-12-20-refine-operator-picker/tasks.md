# Tasks

## 1. Wygląd i przewijanie listy

- [x] 1.1 Nadać niewyróżnionym wierszom styl niewybranych dyplomów, dodać między wierszami odstęp 4 px i zachować zielone wyróżnienie klawiaturą. Porównać okna Operator i Dyplomy w jasnym i ciemnym motywie.
- [x] 1.2 Uwzględnić odstęp w wysokości treści i położeniu wierszy używanym do przewijania. Sprawdzić krótką i długą listę, przejście klawiaturą do pierwszej i ostatniej pozycji oraz widoczność pola nowego znaku.

## 2. Obsługa Esc

- [x] 2.1 Skierować Esc w oknie Operator do istniejącej ścieżki wyboru „brak operatora”, gdy sesja na to pozwala. Sprawdzić działanie przy ustawionym operatorze, z fokusem w polu nowego znaku i przy powtarzanych naciśnięciach podczas zapisu wyboru. Potwierdzić, że kolejne QSO nie mają operatora, a wcześniejsze zachowują przypisania.
- [x] 2.2 Przechwycić Esc w dialogu przy aktywnym multi-op, zachowując otwarte okno. Sprawdzić, że Esc nie uruchamia akcji w tle, zachowuje dotychczasowe działanie poza dialogiem, a Cmd/Ctrl+↑/↓ i Enter nadal pozwalają wybrać operatora. Uruchomić `cargo test --workspace`.
