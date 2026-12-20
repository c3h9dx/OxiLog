# Tasks

## 1. Zależność

- [x] 1.1 Włączyć cechę `sysinfo` w zależności `iced` w `Cargo.toml` workspace. Sprawdzić, że `cargo build -p oxilog-app` przechodzi i że `cargo tree -p oxilog-app -i sysinfo` pokazuje `sysinfo` 0.33 przez `iced_winit`.

## 2. Wpis w Dzienniku

- [x] 2.1 Dodać klucz `log-graphics` w `crates/app/locales/pl.ftl` i `en.ftl` (design D3). Istniejący test kompletności tłumaczeń ma przejść.
- [x] 2.2 Dodać `Message::GraphicsInfo { backend, adapter }` i jego obsługę w `App::update`: jeden wpis INFO, źródło `app`. Test jednostkowy: po wiadomości z `("Dx12", "Microsoft Basic Render Driver")` Dziennik zawiera dokładnie jeden nowy wpis INFO z obiema nazwami. Ten sam test dla `("tiny-skia", "CPU")`.
- [x] 2.3 W `boot_with` połączyć zadanie otwarcia okna głównego z `iced::system::information()`, mapując wynik na `Message::GraphicsInfo` (design D2). Zapytanie nie może iść równolegle z `window::open`. Sprawdzić w teście `boot_with`, że okna otwierane później (`sync_windows`, np. „O programie”) nie wysyłają ponownego zapytania. Jeśli zadań iced nie da się tu łatwo sprawdzić, opisać weryfikację w 3.1.

## 3. Weryfikacja ręczna

- [x] 3.1 Uruchomić `cargo run -p oxilog-app` i sprawdzić, że Dziennik i konsola mają jeden wpis „Grafika: …, karta: …” zaraz po wpisie o starcie programu. Sprawdzić też z `ICED_BACKEND=tiny-skia` (`tiny-skia`, `CPU`), bez otwartego logu, oraz że otwarcie i zamknięcie okna „O programie” nie dodaje kolejnego wpisu. Na Windows przez pulpit zdalny bez karty sprzętowej wpis ma podać `Dx12` i `Microsoft Basic Render Driver`.
- [x] 3.2 W `docs/issue.md` dodać odnośnik: wpis o karcie w Dzienniku pozwala rozpoznać WARP. Sprawdzić, że opis w pliku zgadza się z treścią wpisu z 2.1.
