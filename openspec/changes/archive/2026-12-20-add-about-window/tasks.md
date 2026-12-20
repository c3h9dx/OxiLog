# Zadania

## 1. Okno i menu

- [x] 1.1 Dodać obsługę osobnego okna About w `settings.rs`, `windows.rs` i dyspozytorze aplikacji. Testem obsługi polecenia sprawdzić otwarcie bez logu, zamknięcie i ponowne otwarcie w obu trybach okien.
- [x] 1.2 Podłączyć polecenie do pozycji „O programie OxiLog” w menu aplikacji macOS i do menu Pomoc w pasku Windows i Linuksa. Sprawdzić dostępność pozycji bez logu oraz to, że pojedynczy wybór otwiera dokładnie jedno okno.

## 2. Zawartość okna

- [x] 2.1 Wyświetlić OxiLog i numer wersji z Cargo, dodać etykiety Fluent PL/EN i wykorzystać klucz `menu-about`. W obu językach porównać widoczny numer z wersją pakietu.
- [x] 2.2 Włączyć obsługę obrazów iced, osadzić oba PNG i dobrać obraz do palety widoku. Uruchomić program spoza katalogu projektu i sprawdzić wyświetlanie obu grafik w całości z zachowaniem proporcji.
- [x] 2.3 W otwartym oknie przełączyć Jasny → Ciemny → Jasny, a następnie zmienić wygląd systemu przy ustawieniu System. Porównać obraz po każdej zmianie z odpowiednim plikiem źródłowym i sprawdzić, że nazwa i wersja pozostają czytelne.
