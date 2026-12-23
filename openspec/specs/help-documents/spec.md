# help-documents Specification

## Purpose

Pozwala operatorowi przeczytać pomoc i listę zmian w samym programie, bez internetu i bez szukania plików na dysku.

## Requirements

### Requirement: Okna Pomoc i Lista zmian

Program SHALL pokazywać treść `docs/README.md` w oknie „Pomoc” i treść `CHANGELOG.md` w oknie „Lista zmian” (po angielsku „Help” i „Changelog”). Treść MUST pochodzić z wydania, które jest uruchomione, i być dostępna bez internetu, bez otwartego logu i bez tych plików na dysku. Treść jest taka sama w obu językach interfejsu.

#### Scenario: Pomoc bez logu i internetu

- **GIVEN** zainstalowany program bez otwartego logu i bez połączenia z internetem
- **WHEN** operator wybiera **Pomoc → Pomoc**
- **THEN** widzi okno „Pomoc” z treścią `docs/README.md` z tego wydania

#### Scenario: Lista zmian

- **WHEN** operator wybiera **Pomoc → Lista zmian**
- **THEN** widzi okno „Lista zmian” z treścią `CHANGELOG.md` z tego wydania

#### Scenario: Pusty dokument

- **GIVEN** wydanie zbudowane z pustym `CHANGELOG.md`
- **WHEN** operator otwiera okno „Lista zmian”
- **THEN** okno pokazuje informację, że dokument nie ma jeszcze treści

### Requirement: Osobne okna dokumentów

Okna „Pomoc” i „Lista zmian” SHALL być osobnymi oknami systemowymi w obu trybach okien i mogą być otwarte jednocześnie. Ponowne wybranie polecenia MUST przenieść otwarte okno na wierzch, a nie zamknąć je ani otworzyć drugie.

#### Scenario: Tryb jednookienkowy

- **GIVEN** tryb jednookienkowy
- **WHEN** operator otwiera okno „Pomoc”
- **THEN** pojawia się osobne okno systemowe, a układ ramek się nie zmienia

#### Scenario: Ponowne wybranie polecenia

- **GIVEN** okno „Pomoc” zasłonięte przez okno główne
- **WHEN** operator ponownie wybiera **Pomoc → Pomoc**
- **THEN** to samo okno jest na wierzchu

### Requirement: Wygląd dokumentu

Dokument SHALL być wyświetlany ze sformatowanymi nagłówkami, listami, tabelami, pogrubieniem, kursywą i kodem, a nie jako surowy Markdown. Tekst MUST zawijać się do szerokości okna, dać się przewinąć do końca i być czytelny w jasnym i ciemnym wyglądzie, także z polskimi znakami.

#### Scenario: Formatowanie

- **GIVEN** dokument z nagłówkiem, listą, tabelą i pogrubionym polskim słowem
- **WHEN** operator otwiera jego okno
- **THEN** widzi sformatowaną treść bez znaków składni Markdown, a pogrubione słowo ma krój pisma interfejsu

#### Scenario: Zmiana wyglądu przy otwartym oknie

- **GIVEN** otwarte okno „Pomoc” w jasnym wyglądzie
- **WHEN** operator przełącza program na ciemny wygląd
- **THEN** treść okna od razu jest czytelna na ciemnym tle

### Requirement: Odnośniki w dokumentach

Kliknięcie adresu `http` lub `https` w dokumencie SHALL otwierać go w domyślnej przeglądarce. Gdy przeglądarki nie da się uruchomić, program MUST pokazać błąd na pasku stanu i zapisać go w Dzienniku jako ERROR. Innego odnośnika program MUST NOT otwierać, a kliknięcie zapisuje w Dzienniku wpis WARN `Link <address> not opened: only http and https links are supported`.

#### Scenario: Adres internetowy

- **WHEN** operator klika w oknie „Pomoc” odnośnik do `https://lotw.arrl.org/`
- **THEN** domyślna przeglądarka otwiera ten adres

#### Scenario: Odnośnik do pliku

- **GIVEN** dokument z odnośnikiem do `shortcuts.md`
- **WHEN** operator go klika
- **THEN** nic się nie otwiera, a w Dzienniku jest wpis WARN `Link shortcuts.md not opened: only http and https links are supported`

#### Scenario: Brak przeglądarki

- **GIVEN** system, w którym nie da się uruchomić przeglądarki
- **WHEN** operator klika adres internetowy
- **THEN** pasek stanu pokazuje błąd z tym adresem, a Dziennik zawiera ten sam komunikat jako ERROR
