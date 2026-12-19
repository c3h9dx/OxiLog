# Propozycja

## Dlaczego

HLog dziś zawsze przyjmuje jasny albo ciemny wygląd z ustawień systemu. Operator, który chce np. ciemnego logu w nocy przy jasnym systemie, musi zmienić motyw całego systemu.

## Co się zmienia

- W menu Okno pojawia się podmenu „Wygląd” z trzema wzajemnie wykluczającymi się pozycjami: System, Jasny, Ciemny. Bieżący wybór jest zaznaczony. Dotyczy natywnego menu macOS i paska menu na Windows i Linuksie.
- System (domyślnie) zachowuje dzisiejsze działanie: wygląd podąża za motywem systemu, także po jego zmianie w trakcie pracy. Jasny i Ciemny wymuszają wygląd niezależnie od systemu.
- Zmiana działa od razu we wszystkich otwartych oknach i ramkach, w obu trybach okien, bez ponownego uruchomienia.
- Wybór jest ustawieniem tej kopii programu: zapisuje się w lokalnym pliku ustawień i wraca po ponownym uruchomieniu.

## Możliwości

### Nowe możliwości

- `ui-theme`: wybór jasnego, ciemnego albo systemowego wyglądu interfejsu z menu, jego zastosowanie do okien i zapamiętanie.

### Zmieniane możliwości

## Wpływ

- `crates/app`: ustawienia (`settings.rs`), nowe polecenie menu (`state.rs`), menu natywne macOS (`menu_macos.rs`) i pasek menu (`menubar.rs`), funkcja motywu programu (`main.rs`, `app.rs`) oraz tłumaczenia PL/EN.
- Bez nowych zależności: iced 0.14 przyjmuje motyw okna albo brak motywu, co oznacza motyw systemu, i sam dopasowuje do niego paski tytułu okien.
- Starsze pliki ustawień bez tego pola wczytują się z wyborem System, więc wygląd po aktualizacji się nie zmienia.
