# Zadania

## 1. Próba mechanizmu (D10)

- [x] 1.1 Przygotować w `spikes/self-update` mały program iced z `cargo-packager-updater` 0.2.3, kluczem testowym i kolejnością instalacji z D6; sprawdzić, że aktualizacja 0.1.0 → 0.1.1 działa na macOS, także po zamknięciu przez Cmd+Q, i zapisać wynik w `design.md`
- [x] 1.2 Sprawdzić próbę na Linuksie z AppImage: po aktualizacji działa 0.1.1, a nowy proces nie dziedziczy zmiennych starego AppImage; zapisać wynik w `design.md`
- [x] 1.3 Sprawdzić próbę na Windows z instalatorem NSIS zawierającym DLL Hamlib: instalacja bez praw administratora, aktualizacja i ponowne uruchomienie; zapisać wynik w `design.md`
- [x] 1.4 Sprawdzić na macOS, czy po podmianie `OxiLog.app` z podpisem ad hoc system ponownie pyta o sieć lokalną; zapisać wynik w `design.md`. Gdy D1 albo D6 nie działa na którymś systemie, przerwać i uzgodnić plan

## 2. Sprawdzanie i kontrola paczki

- [x] 2.1 Dodać moduł aktualizacji z adresem i kluczem publicznym (D4), sprawdzaniem wersji i limitami czasu (D5); testy z lokalnym serwerem: nowsza, równa i starsza wersja, brak wydania, błędny JSON oraz zapytanie bez danych użytkownika
- [x] 2.2 Dodać kontrolę nazwy z podpisanego komentarza (D3); testy: poprawna paczka, zmieniona treść, inny klucz, starsza paczka podana jako nowa, paczka dla innego systemu
- [x] 2.3 Dodać rozpoznawanie sposobu instalacji (D7); testy wszystkich wierszy tabeli oraz `.zip`, katalogu budowania i tymczasowego położenia na macOS

## 3. Okno i instalacja

- [x] 3.1 Dodać polecenie „Sprawdź aktualizacje…” w menu Pomoc na trzech systemach, nieaktywne przy wyłączonym łączeniu z internetem; testy kolejności menu, stanu nieaktywnego i braku zapytania przy starcie programu
- [x] 3.2 Dodać okno aktualizacji ze stanami z D5, opisem zmian i tekstami pl/en; testy każdego stanu, anulowania, ponowienia i pominięcia wyniku starszej próby oraz obejrzenie okna w jasnym i ciemnym wyglądzie
- [x] 3.3 Dodać instalację i ponowne uruchomienie w kolejności z D6; testy: ustawienia zapisane przed zakończeniem, błąd podmiany zostawia program otwarty, ostrzeżenie o innych kopiach tylko na Windows
- [x] 3.4 Dodać wpisy Dziennika INFO, ERROR i DEBUG według specyfikacji; test treści i poziomu wpisów dla sukcesu, braku nowszej wersji, anulowania, błędu sieci i błędu podpisu
- [x] 3.5 Opisać aktualizację w `docs/README.md`; sprawdzić, że okno Pomoc pokazuje nowy rozdział

## 4. Instalator dla Windows

- [x] 4.1 Zmienić `crates/app/packager-windows.toml` z `.msi` na NSIS z trybem `currentUser` i polskim plikiem tekstów (D8) oraz poprawić wzmianki o `.msi` w `README.md` i komentarzach; sprawdzić w CI, że instalator powstaje, a po cichej instalacji obok programu są DLL Hamlib, `LICENSES`, `contests` i `uninstall.exe`, a w `LICENSES` jest `libusb-LICENSE.txt`
- [x] 4.2 Sprawdzić na Windows instalację i odinstalowanie po polsku i angielsku: skrót w menu Start działa, a odinstalowanie zostawia logi i ustawienia

## 5. Wydania

- [x] 5.1 Dodać skrypt porównujący wersję z tagu ze wszystkimi plikami, które ją zawierają; test zgodnych wersji i niezgodności w każdym pliku
- [x] 5.2 Dodać skrypt składający `latest.json` z podpisów i sekcji `CHANGELOG.md`; test, że moduł aktualizacji poprawnie czyta wynik, a brak podpisu lub sekcji kończy się błędem
- [x] 5.3 Wydzielić wspólne pakowanie i dodać `release.yml` (D9); sprawdzić, że `build.yml` nadal tworzy trzy paczki, a `release.yml` ma prawo zapisu i sekrety tylko w potrzebnych miejscach
- [ ] 5.4 Autor: utworzyć klucz z hasłem, zapisać jego kopię poza GitHubem i dodać dwa sekrety; potwierdzić przez podpisanie próbnego pliku w CI i sprawdzenie go kluczem publicznym z repozytorium
- [ ] 5.5 Opisać w `README.md` instalację z wydania na trzech systemach oraz przygotowanie, publikację i wycofanie wydania; przejść opis krok po kroku przy zadaniu 6.1

## 6. Sprawdzenie całości

- [ ] 6.1 Utworzyć za zgodą autora testowe wydania 0.1.0 i 0.1.1 z osobnym adresem opisu wydania (D4) i sprawdzić pełną aktualizację na macOS, Windows i Linuksie: ustawienia i log zostają, a Dziennik ma opisane wpisy
- [ ] 6.2 Uruchomić raz pełny zestaw testów, clippy i `openspec validate add-self-update --strict`; sprawdzić wynik CI na trzech systemach

## Workflow follow-up

- Przed pierwszym publicznym wydaniem wdrożyć `add-third-party-licenses`.
