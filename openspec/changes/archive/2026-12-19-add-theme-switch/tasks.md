# Zadania

## 1. Ustawienie i motyw programu

- [x] 1.1 Dodać `ThemePref` (System, Light, Dark) i pole `Settings::theme` z wartością domyślną System, polecenie `Command::SetTheme` dostępne bez logu oraz `App::theme` zwracające `None`, `Theme::Light` albo `Theme::Dark` i podpiąć je w `iced::daemon`. Testy: starszy plik ustawień bez pola wczytuje się z System i zachowuje inne ustawienia, wybór zapisuje się i wraca po ponownym wczytaniu, a `App::theme` po poleceniu daje oczekiwany motyw dla okna głównego i okna osobnego.

## 2. Menu Okno

- [x] 2.1 Dodać podmenu „Wygląd” z pozycjami System, Jasny i Ciemny w natywnym menu macOS (zaznaczenie bieżącej pozycji w `NativeMenu::sync`) i w pasku menu Windows/Linux, z tłumaczeniami PL/EN. Test paska menu sprawdza obecność trzech pozycji, znacznik przy bieżącej i dostępność bez logu. Ręcznie sprawdzić na macOS: przełączanie w obu trybach okien zmienia od razu wszystkie okna i Mapę, wybór System podąża za zmianą motywu systemu, a Ciemny zostaje po ponownym uruchomieniu. Opisać wybór wyglądu w README.
