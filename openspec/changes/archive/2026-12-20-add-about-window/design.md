# Projekt okna „O programie OxiLog”

## Kontekst

Na macOS moduł `menu_macos.rs` używa systemowego panelu About z biblioteki muda. Na Windows i Linuksie moduł `menubar.rs` buduje pasek menu w iced. Istnieją już tłumaczenia `menu-about` i obsługa osobnych okien, w tym Dziennika dostępnego przed otwarciem logu.

## Granice projektu

Jeden widok iced odpowiada za treść na wszystkich platformach. Okno jest informacyjne i działa niezależnie od układu ramek i danych QSO.

## Decyzje

- Dodać `WindowKind::About` jako osobne okno dostępne bez logu. Skierować istniejącą pozycję w menu aplikacji macOS i nową pozycję w menu Pomoc na Windows i Linuksie do wspólnego polecenia przełączającego okno. Pozwoli to otwierać i zamykać pojedyncze okno z menu zgodnie z wymaganiami przestrzeni roboczej.
- Pokazać nazwę produktu OxiLog oraz przetłumaczoną etykietę z wartością `env!("CARGO_PKG_VERSION")`. Pakiet dziedziczy wersję z głównego manifestu Cargo, więc kolejne wydania automatycznie podadzą właściwy numer.
- Włączyć obsługę obrazów w iced i dołączyć oba PNG podczas kompilacji przez `include_bytes!`. Wyświetlać obraz nad tekstem, dopasowując go do dostępnego miejsca z zachowaniem proporcji 3:2. Uchwyt obrazu wybierać według `extended_palette().is_dark` przy rysowaniu widoku z rozstrzygniętym motywem iced. Sama preferencja System nie określa jasności.
- Użyć mechanizmu tłumaczeń Fluent dla tytułu, menu Pomoc i etykiety wersji. Nazwa własna OxiLog pozostaje wspólna dla obu języków.

## Ryzyka i weryfikacja

Systemowy panel macOS może przejąć polecenie przed aplikacją. Zastąpić predefiniowaną pozycję zwykłym elementem muda i sprawdzić, że kliknięcie otwiera tylko widok OxiLog. Uruchomienie z katalogu innego niż repozytorium sprawdzi, czy wydanie ma obie grafiki. Przełączenie wyglądu systemowego przy otwartym oknie sprawdzi aktualizację obrazu.
