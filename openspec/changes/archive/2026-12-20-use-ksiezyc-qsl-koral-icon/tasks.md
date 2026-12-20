# Zadania

## 1. Aktualizacja zasobów

- [x] 1.1 Skopiować `assets/ksiezyc-qsl-koral.icns` do `assets/icon.icns` i potwierdzić identyczność przez `cmp`.
- [x] 1.2 Uruchomić `assets/make-icons.sh`. Porównać obraz PNG 256 px i obrazy ICO 16, 32, 48 i 256 px z odpowiednimi wariantami źródła, uwzględniając przezroczystość.
- [x] 1.3 W sekcji README o ikonach podać ścieżkę źródłową oraz polecenia kopiowania i generowania. Wykonać je ponownie i sprawdzić, czy odtwarzają te same obrazy.

## 2. Weryfikacja wydania

- [x] 2.1 Uruchomić testy modułu `icon` dla pakietu aplikacji, w tym test wpisu WARN po błędzie odczytu. Zbudować program z nowymi zasobami.
- [x] 2.2 Sprawdzić nową ikonę w Docku przy uruchomieniu programu, zasób ICNS świeżo zbudowanego pakietu macOS oraz powiązanie wygenerowanego ICO z zasobem EXE na Windows.
