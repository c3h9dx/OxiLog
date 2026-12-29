# Projekt

## Context

Motywacja i zakres: `proposal.md`. Stan obecny:

- `build.yml` tworzy po wysłaniu na `dev` paczki `.tar.gz` z `OxiLog.app`, AppImage i `.zip` dla Windows jako artefakty przebiegu. Wydań na GitHubie nie ma.
- `cargo-packager` 0.11.8 już pakuje program i umie podpisywać paczki. Konfiguracja dla Windows tworzy `.msi`, ale tylko lokalnie.
- Wersja jest wpisana w `Cargo.toml`, `packager-linux.toml` i `packager-windows.toml`.
- `App::quit()` zapisuje ustawienia, kończy udostępnianie i zamyka program przez `iced::exit()`.

Ustalenia z kodu `cargo-packager-updater` 0.2.3:

- Podpis minisign jest obowiązkowy.
- Pobranie z kontrolą podpisu (`download`) i instalacja (`install`) to osobne wywołania. Oba blokują wątek.
- Na Windows `install` uruchamia instalator i od razu kończy proces. Na macOS i Linuksie podmienia pliki i wraca, bez ponownego uruchomienia programu.
- Wersja 0.2.3 nie sprawdza, czy podpis dotyczy zapowiedzianej wersji. Poprawka jest w gałęzi `main`, ale nie w wydaniu.

## Goals / Non-Goals

**Goals:**

- Podmiana plików w gotowej bibliotece; w programie tylko decyzje, okno i kolejność zamykania.
- Błąd na dowolnym etapie przed instalacją nie zmienia zainstalowanej wersji.

**Non-Goals:**

- Własny kod podmiany plików i własny serwer aktualizacji.
- Ochrona przed przejęciem klucza prywatnego.

## Decisions

### D1. `cargo-packager-updater` zamiast własnej podmiany

Biblioteka pasuje do używanego już `cargo-packager`, a na Windows pracę wykonuje zwykły instalator. Odrzucone: własna podmiana plików (więcej kodu w najbardziej ryzykownym miejscu) i `self_update` (głównie pojedyncze pliki programu, a nie `.app` i instalator). Koszt to druga wersja `reqwest`.

### D2. Klucz projektu

Parę kluczy tworzy autor poleceniem `cargo packager signer generate`, z hasłem. Klucz prywatny i hasło są w sekretach GitHub Actions `CARGO_PACKAGER_SIGN_PRIVATE_KEY` i `CARGO_PACKAGER_SIGN_PRIVATE_KEY_PASSWORD` oraz w kopii poza GitHubem. Klucz publiczny jest w repozytorium i w programie. Sekrety dostaje tylko krok podpisywania w `release.yml`, nigdy `build.yml` ani `ci.yml`.

### D3. Podpis obejmuje nazwę z wersją i systemem

`cargo-packager` wpisuje do podpisanego komentarza nazwę pliku. CI najpierw nadaje paczkom końcowe nazwy, a dopiero potem je podpisuje:

| System | Plik | `format` |
|---|---|---|
| `macos-aarch64` | `OxiLog-<wersja>-macos-arm64.app.tar.gz` | `app` |
| `linux-x86_64` | `OxiLog-<wersja>-linux-x64.AppImage` | `appimage` |
| `windows-x86_64` | `OxiLog-<wersja>-windows-x64-setup.exe` | `nsis` |

Po `download()`, który potwierdza podpis, program odczytuje nazwę z komentarza podpisu i porównuje ją z nazwą oczekiwaną dla zapowiedzianej wersji i systemu. Inna nazwa albo jej brak oznacza odrzucenie. To zamyka lukę wersji 0.2.3 bez czekania na nowe wydanie biblioteki. Odrzucone: zależność od gałęzi `main`.

### D4. `latest.json` w wydaniu GitHuba

Adres: `https://github.com/c3h9dx/OxiLog/releases/latest/download/latest.json`. GitHub pomija tam szkice i wersje testowe, więc publikacja szkicu jest momentem udostępnienia aktualizacji. Plik zawiera wersję, datę, opis i dla każdego systemu adres, podpis oraz format. Opis pochodzi z sekcji tej wersji w `CHANGELOG.md`. Odrzucone: API GitHuba, bo i tak nie podaje podpisów w formacie biblioteki.

Adres i klucz publiczny można zmienić przy budowaniu zmiennymi `OXILOG_UPDATE_URL` i `OXILOG_UPDATE_KEY`, co służy próbom. `release.yml` kończy się błędem, gdy są ustawione. Działający program nie czyta takich zmiennych.

### D5. Okno i stany

Osobne okno „Aktualizacja”, jak „O programie”, dostępne w obu trybach okien i bez logu:

```
 Sprawdzanie --> Aktualny
      |    \---> Błąd --> [Ponów]
      v
  Dostępna --> Pobieranie --> Instalacja --> koniec programu
      ^            |              |
      |        [Anuluj]         Błąd (macOS, Linux)
      +------------+
```

Sprawdzanie i pobieranie działają w osobnym wątku, żeby trwające pobieranie nie wstrzymywało zamknięcia programu. Podmiana na macOS i Linuksie działa w `spawn_blocking`, więc zamknięcie programu czeka na jej koniec. Każda próba ma numer, a wynik starszej próby jest pomijany, więc anulowane pobieranie nie uruchomi instalacji. Biblioteka nie przerywa pobierania: po anulowaniu jego wynik jest wyrzucany. Limit czasu sprawdzenia to 15 s, a pobierania 15 min, bo domyślny limit klienta HTTP jest za krótki dla dużej paczki. Nagłówek User-Agent to `OxiLog/<wersja>`, bez danych użytkownika.

Opis zmian korzysta z widoku Markdown okien Pomoc i Lista zmian.

### D6. Kolejność instalacji

- **macOS i Linux:** `install()` przy otwartym programie, potem zwykłe `quit()`. Błąd można więc pokazać w oknie, a program działa dalej. Po sukcesie `main` po zakończeniu pętli iced uruchamia nową wersję: `open -n <OxiLog.app>` albo plik AppImage, bez zmiennych środowiska dodanych przez poprzedni AppImage.
- **Windows:** najpierw `quit()`, a `install()` dopiero w `main` po zakończeniu pętli iced, bo wywołanie kończy proces. Instalator działa w trybie `passive`: pokazuje postęp i błędy, a na końcu uruchamia program.

Dzięki temu nowa wersja otwiera log dopiero po zamknięciu go przez starą. Odrzucone: `install()` na Windows w trakcie pracy, bo pomija `quit()`.

### D7. Kiedy program może się podmienić

| System | Warunek |
|---|---|
| macOS | plik programu w `*.app/Contents/MacOS`, ścieżka bez `/AppTranslocation/` |
| Linux | zmienna `APPIMAGE` wskazuje istniejący plik |
| Windows | `uninstall.exe` obok `oxilog.exe` |

W pozostałych przypadkach okno pokazuje powód i przycisk strony wydania. Funkcja rozpoznająca dostaje system, ścieżkę i środowisko jako argumenty, wzorem `package_dir_for`, więc testy sprawdzają wszystkie systemy na jednym.

### D8. Instalator NSIS

NSIS zastępuje `.msi`: `crates/app/packager-windows.toml` zmienia format z `wix` na `nsis` w trybie `currentUser`, z tymi samymi zasobami i językami polskim i angielskim. Jeden instalator wystarcza, a `.msi` nie budował się w CI i nie aktualizowałby się sam. `cargo-packager` nie ma polskich tekstów, więc dochodzi własny plik `.nsh`. `.zip` zostaje w wydaniu jako wersja przenośna. Odinstalowanie nie proponuje usunięcia danych, bo w katalogu danych mogą być QSO niewysłane jeszcze na serwer. Biblioteki Visual C++ są wbudowane w `oxilog.exe` (`crt-static` w `.cargo/config.toml`), bo na czystym Windows program kończył się błędem braku `VCRUNTIME140.dll`; `package.yml` sprawdza importy. Odrzucone: dołączanie Visual C++ Redistributable, bo wymaga praw administratora. Aktualizacja podaje instalatorowi `/NS`: bez tego przy każdej tworzyłby skrót na pulpicie. Kto ma program z dawnego `.msi`, odinstalowuje go przed instalacją `setup.exe`; dane użytkownika zostają, bo są poza katalogiem programu. Instalator zamyka wszystkie procesy `oxilog.exe`, dlatego okno o tym uprzedza.

### D9. Wydanie w CI

`release.yml` na tagu `v*`:

1. Skrypt porównuje wersję z tagu ze wszystkimi miejscami, w których jest wpisana.
2. Trzy systemy budują paczki tak jak `build.yml`, i sprawdzają ich zawartość.
3. Po sukcesie wszystkich trzech zadanie podpisujące nadaje paczkom końcowe nazwy, podpisuje je, sprawdza podpisy kluczem publicznym z repozytorium i składa `latest.json`.
4. Ostatnie zadanie tworzy szkic wydania.

Tylko ostatnie zadanie ma prawo zapisu do repozytorium. Klucz dostaje tylko osobne zadanie podpisujące, które nie uruchamia kodu projektu poza skryptami wydania. Wspólne kroki pakowania są w `package.yml`, wywoływanym z `build.yml` i `release.yml`, żeby się nie rozjechały.

### D10. Najpierw próba

Przed oknem i CI powstaje próba w `spikes/self-update`: aktualizacja 0.1.0 → 0.1.1 na trzech systemach, z kluczem testowym. Sprawdza rzeczy, których nie da się ustalić z kodu:

- instalator NSIS z DLL Hamlib, polskimi tekstami i ponownym uruchomieniem,
- powrót z pętli iced do `main` na każdym systemie, na macOS także po Cmd+Q,
- zachowanie zgody na sieć lokalną na macOS po podmianie programu z podpisem ad hoc.

Gdy próba wykaże, że D1 albo D6 nie działa na którymś systemie, plan wraca do uzgodnienia, zanim powstanie dalszy kod.

Wyniki:

- **macOS 27.2, 2026-12-28:** aktualizacja 0.1.0 → 0.1.1 przeszła bez klikania. `install()` podmienia `.app` przy otwartym programie, Cmd+Q z własnego menu wraca z pętli iced do `main`, a `open -n` uruchamia nową wersję. Podpis ad hoc po podmianie jest poprawny. Archiwum tworzy się z `COPYFILE_DISABLE=1`, żeby `tar` nie dodał plików `._*`: biblioteka usuwa pierwszy człon każdej ścieżki.
- **Sieć lokalna na macOS 27.2, 2026-12-28:** wersja 0.1.0 bez zgody dostała „No route to host”, a po udzieleniu zgody połączyła się z ruterem. Wersja 0.1.1 po podmianie połączyła się od pierwszej próby, więc zgoda została zachowana mimo innego podpisu ad hoc.
- **Linux (Ubuntu 22.04, przebieg 52296286438, 2026-12-28):** AppImage podmienia się przy otwartym programie, a nowa wersja działa z własnego punktu montowania i nie dziedziczy zmiennych starej. Próba pokazała jednak, że dziedziczy katalog bieżący z punktu montowania starej wersji, więc uruchomienie w programie ustawia katalog pliku AppImage.
- **Windows (ten sam przebieg):** `setup.exe` z DLL Hamlib instaluje się w `%LOCALAPPDATA%` z wpisem tylko w `HKCU` i manifestem `asInvoker`, czyli bez praw administratora. Po wyjściu z pętli iced instalator zaktualizował program i uruchomił 0.1.1, a odinstalowanie usunęło katalog programu. Wygląd polskich okien instalatora sprawdza dopiero zadanie 4.2.

## Risks / Trade-offs

- [Zgubiony klucz prywatny: wydane wersje nie przyjmą kolejnych] → kopia poza GitHubem; wtedy jednorazowa ręczna instalacja z nowym kluczem.
- [Przejęty klucz lub konto GitHub z dostępem do CI] → 2FA, sekrety tylko w kroku podpisywania, ręczna publikacja szkicu.
- [Inna wersja macOS może ponownie zapytać o sieć lokalną po aktualizacji] → w próbie (D10) zgoda została zachowana; pewność daje dopiero certyfikat Apple.
- [Biblioteka na macOS usuwa kopię starej wersji także przy błędzie ostatniego kroku] → ryzyko jest małe, bo to zmiana nazwy na tym samym dysku; dane użytkownika są poza `OxiLog.app`, a program można pobrać ponownie.
- [Antywirus lub SmartScreen zatrzyma instalator bez certyfikatu] → program już się wtedy zamknął; stara wersja zostaje, a dokumentacja opisuje ręczną instalację.
- [Aktualizacja zmienia schemat logu] → od pierwszego publicznego wydania każda zmiana schematu wymaga migracji istniejących logów. To zasada dla późniejszych zmian, nie część tej.

## Migration Plan

1. Próba, potem kod programu, instalator i `release.yml`.
2. Autor tworzy klucz i sekrety.
3. Próbny przebieg na wydaniu testowym, potem pierwsze publiczne wydanie po wdrożeniu `add-third-party-licenses`.

Wycofanie wadliwego wydania: usunięcie go albo oznaczenie jako testowe, dzięki czemu `latest` wskaże poprzednie. Kto już zaktualizował program, dostanie poprawkę jako wyższy numer.
