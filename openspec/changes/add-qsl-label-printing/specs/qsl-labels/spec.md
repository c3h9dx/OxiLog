# Zmiany specyfikacji

## Purpose

Określa druk naklejek na karty QSL: wybór kart z kolejki, podział łączności na naklejki, układ arkusza, drukowanie i oznaczanie kart jako wysłanych.

## ADDED Requirements

### Requirement: Okno Drukuj karty QSL
Polecenie QSL → Drukuj karty… SHALL otwierać okno „Drukuj karty QSL”, dostępne przy otwartym logu. Okno MUST być zawsze osobnym oknem systemowym i MUST NOT blokować New QSO. Zamknięcie logu MUST je zamknąć. Ponowny wybór polecenia MUST pokazać okno już otwarte.

#### Scenario: Logowanie przy otwartym oknie
- **GIVEN** tryb jednookienkowy i otwarte okno „Drukuj karty QSL”
- **WHEN** operator zapisuje nowe QSO w New QSO
- **THEN** QSO jest w logu, a okno druku pozostaje otwarte

#### Scenario: Brak logu
- **GIVEN** program bez otwartego logu
- **WHEN** operator otwiera menu QSL
- **THEN** polecenie „Drukuj karty…” jest nieaktywne

### Requirement: Karty do druku
Okno SHALL pokazywać wszystkie karty ze stanem „w kolejce do druku”, pogrupowane jak na naklejkach, ze znakiem, liczbą QSO, drogą i managerem. Operator MUST móc wyłączyć z druku każdą grupę i ograniczyć listę do jednej drogi. Po otwarciu okna wszystkie grupy MUST być wybrane. Okno MUST podawać liczbę wybranych QSO, naklejek i stron.

#### Scenario: Tylko karty z kolejki
- **GIVEN** QSO z DL1ABC „w kolejce do druku”, z OK1XYZ „wysłana” i z G4ABC „poproszono o kartę”
- **WHEN** operator otwiera okno
- **THEN** lista ma tylko DL1ABC

#### Scenario: Ograniczenie do biura
- **GIVEN** karty DL1ABC przez biuro i 5X7W direct
- **WHEN** operator wybiera drogę „biuro”
- **THEN** lista, liczby i wydruk obejmują tylko DL1ABC

#### Scenario: Karta dodana przy otwartym oknie
- **GIVEN** otwarte okno
- **WHEN** operator ustawia w Edycji QSO kartę F5ABC jako „w kolejce do druku” i zapisuje QSO
- **THEN** F5ABC pojawia się na liście jako wybrana

#### Scenario: Pusta kolejka
- **GIVEN** log bez kart w kolejce
- **WHEN** operator otwiera okno
- **THEN** okno informuje, że kolejka jest pusta i że kartę dodaje się w Edycji QSO, a druk kart jest nieaktywny

### Requirement: Podział na naklejki
Jedna naklejka SHALL zawierać łączności o tym samym znaku korespondenta, managerze, drodze, efektywnym znaku stacji i własnym lokatorze, od najstarszej. Łączności ponad pojemność naklejki MUST trafić na następną. Pojemność wynika z wysokości naklejki i MUST wynosić od 1 do 5. Naklejki MUST być ułożone według drogi, a w niej według odbiorcy karty: managera albo korespondenta.

#### Scenario: Kilka łączności z jedną stacją
- **GIVEN** arkusz Avery L7160 i 7 kart w kolejce dla OK1XYZ z tego samego znaku stacji i lokatora
- **WHEN** program dzieli karty na naklejki
- **THEN** pierwsza naklejka ma 5 najstarszych łączności, a druga 2

#### Scenario: Łączność z terenu
- **GIVEN** karty dla DL1ABC z łączności spod SP9XYZ i spod SP9XYZ/P
- **WHEN** program dzieli karty na naklejki
- **THEN** każdy znak stacji ma osobną naklejkę

#### Scenario: Wspólny manager
- **GIVEN** karty przez biuro dla 5X7W i J51A z managerem DL9XYZ oraz dla F5ABC bez managera
- **WHEN** program układa naklejki
- **THEN** naklejki 5X7W i J51A są obok siebie, przed F5ABC

### Requirement: Treść naklejki
Naklejka SHALL zawierać znak korespondenta, „via” ze znakiem managera, gdy jest podany, a dla każdej łączności datę, czas UTC, pasmo, emisję i raport nadany. MUST mieć też efektywny znak stacji, własny lokator i potwierdzenie łączności dwustronnej: „Confirming our 2-way QSO”, a przy kilku łącznościach „Confirming our 2-way QSOs”. Teksty stałe MUST być po angielsku niezależnie od języka programu. Żaden tekst MUST NOT wychodzić poza naklejkę ani nachodzić na inny.

#### Scenario: Karta przez managera
- **GIVEN** QSO z 5X7W z 2026-12-01 12:34 UTC na 10M w FT8 z raportem -08 i managerem DL9XYZ
- **WHEN** program tworzy naklejkę
- **THEN** naklejka ma „5X7W”, „via DL9XYZ” i wiersz z 2026-12-01, 12:34, 10M, FT8 i -08, a nad tabelą „Confirming our 2-way QSO”

#### Scenario: Długie znaki
- **GIVEN** QSO z VP2E/SP9WMW/QRP z managerem SP9ZZZ/M
- **WHEN** program tworzy naklejkę
- **THEN** oba znaki są w całości widoczne w jednej linii i nie nachodzą na siebie

### Requirement: Prośba o kartę na naklejce
Naklejka SHALL mieć tekst „TNX QSL”, gdy we wszystkich jej łącznościach karta QSL korespondenta jest otrzymana, a w przeciwnym razie „PSE QSL”.

#### Scenario: Część kart otrzymana
- **GIVEN** naklejka z dwiema łącznościami z DL1ABC, z których jedna ma otrzymaną kartę QSL
- **WHEN** program tworzy naklejkę
- **THEN** naklejka ma „PSE QSL”

### Requirement: Format arkusza
Okno SHALL pozwalać wybrać format Avery L7160 (A4, 3 × 7 naklejek 63,5 × 38,1 mm) albo własny format na A4 z rozmiarem naklejki, liczbą kolumn i wierszy, marginesami i krokiem w milimetrach. Format, w którym naklejki nie mieszczą się na stronie, nachodzą na siebie albo są mniejsze niż 40 × 20 mm, MUST uniemożliwić druk ze wskazaniem przyczyny. Wybór MUST być zapamiętany lokalnie.

#### Scenario: Własny format
- **WHEN** operator podaje 2 kolumny i 8 wierszy naklejek 99,1 × 33,9 mm z marginesami 4,65 i 12,9 mm oraz krokiem 101,6 i 33,9 mm
- **THEN** arkusz ma 16 naklejek w tych miejscach, także po ponownym uruchomieniu programu

#### Scenario: Naklejki poza stroną
- **WHEN** operator podaje 4 kolumny naklejek o szerokości 63,5 mm
- **THEN** druk jest nieaktywny, a okno informuje, że naklejki nie mieszczą się na szerokość

### Requirement: Napoczęty arkusz
Okno SHALL pokazywać rysunek pierwszego arkusza i pozwalać wskazać na nim kliknięciem pierwszą wolną naklejkę. Wcześniejsze miejsca MUST zostać puste, a następne arkusze MUST zaczynać się od pierwszej naklejki. Po otwarciu okna pierwszą wolną MUST być pierwsza naklejka arkusza.

#### Scenario: Druk od piątej naklejki
- **GIVEN** arkusz Avery L7160 i 20 naklejek do druku
- **WHEN** operator klika piątą naklejkę na rysunku
- **THEN** pierwsza strona ma 4 puste miejsca i 17 naklejek, a druga 3 naklejki od początku arkusza

### Requirement: Dopasowanie wydruku
Okno SHALL pozwalać przesunąć cały wydruk w poziomie i w pionie o wartość od -20 do 20 mm, zapamiętaną lokalnie. Polecenie „Strona próbna” MUST drukować obrysy wszystkich naklejek wybranego formatu z tym przesunięciem, bez danych łączności, także przy pustej kolejce, i MUST NOT pytać o oznaczenie kart.

#### Scenario: Korekta przesunięcia
- **GIVEN** przesunięcie X 1,0 mm i Y -0,5 mm
- **WHEN** operator drukuje stronę próbną
- **THEN** obrysy są 1 mm w prawo i 0,5 mm w górę od miejsc wynikających z formatu

### Requirement: Druk na macOS
Na macOS polecenie „Drukuj…” SHALL otwierać systemowe okno drukowania z podglądem arkuszy, papierem A4 i skalą 100%, bez możliwości zmiany skali i zakresu stron. Przy otwartym oknie drukowania program MUST nadal odbierać dane z radia i clustera.

#### Scenario: Podgląd i skala
- **GIVEN** 18 naklejek do druku na macOS
- **WHEN** operator wybiera „Drukuj…”
- **THEN** systemowe okno drukowania pokazuje jeden arkusz z 18 naklejkami i nie ma ustawienia skali

#### Scenario: Radio w trakcie drukowania
- **GIVEN** otwarte systemowe okno drukowania i połączone radio
- **WHEN** operator przestraja radio
- **THEN** pasek stanu pokazuje nową częstotliwość

### Requirement: Druk na Windows i Linuksie
Na Windows i Linuksie polecenie „Drukuj…” SHALL otwierać arkusze jako PDF w domyślnym programie systemu. Okno MUST przypominać o papierze A4 i skali 100%. Plik MUST mieć rzeczywiste wymiary, a program MUST go usunąć przy zamknięciu, o ile system na to pozwala.

#### Scenario: Otwarcie PDF
- **GIVEN** 18 naklejek do druku na Linuksie
- **WHEN** operator wybiera „Drukuj…”
- **THEN** domyślny podgląd PDF pokazuje jedną stronę A4, a okno programu przypomina o skali 100%

### Requirement: Oznaczanie wydrukowanych kart
Po wydruku na macOS albo otwarciu PDF okno SHALL zapytać, czy oznaczyć wydrukowane karty jako wysłane, i podać liczbę QSO. Zgoda MUST ustawić stan „wysłana” z bieżącą datą UTC wszystkim kartom z tego wydruku, które nadal są w kolejce, albo żadnej. Odmowa, brak odpowiedzi i rezygnacja z drukowania MUST zostawić karty w kolejce.

#### Scenario: Wydruk udany
- **GIVEN** wydruk 24 QSO i pytanie o oznaczenie
- **WHEN** operator się zgadza
- **THEN** 24 QSO mają kartę „wysłana” z dzisiejszą datą UTC i znikają z listy

#### Scenario: Zacięty papier
- **GIVEN** wydruk 24 QSO i pytanie o oznaczenie
- **WHEN** operator odmawia
- **THEN** wszystkie 24 QSO są nadal w kolejce i na liście

#### Scenario: Rezygnacja na macOS
- **WHEN** operator zamyka systemowe okno drukowania bez drukowania
- **THEN** program nie pyta o oznaczenie, a karty są nadal w kolejce

#### Scenario: Karta zmieniona w międzyczasie
- **GIVEN** wydruk z QSO z DL1ABC i pytanie o oznaczenie
- **WHEN** operator zmienia w Edycji QSO kartę DL1ABC na „nie wysyłać”, a potem zgadza się na oznaczenie
- **THEN** karta DL1ABC jest nadal „nie wysyłać”, a pozostałe są „wysłane”

### Requirement: Błąd drukowania
Gdy arkusza nie da się utworzyć, zapisać, otworzyć albo wydrukować, okno SHALL pokazać przyczynę, a karty MUST zostać w kolejce bez pytania o oznaczenie.

#### Scenario: Brak programu do PDF
- **GIVEN** Linux bez programu otwierającego PDF
- **WHEN** operator wybiera „Drukuj…”
- **THEN** okno pokazuje błąd, a karty są nadal w kolejce

### Requirement: Wpisy o druku naklejek w Dzienniku
Program SHALL dodać wpis INFO po wysłaniu do druku, po otwarciu PDF i po oznaczeniu kart, z liczbami, a wpis ERROR z przyczyną po błędzie. Rezygnacja i strona próbna SHALL dawać wpis DEBUG. Wpisy MUST NOT zawierać ścieżki pliku ani znaków korespondentów.

#### Scenario: Wpisy po druku na macOS
- **WHEN** operator drukuje 24 QSO na 18 naklejkach i jednej stronie, a potem oznacza je jako wysłane
- **THEN** Dziennik ma wpisy INFO `QSL labels: sent to printer: labels=18, qsos=24, pages=1` i `QSL labels: marked as sent: qsos=24`

#### Scenario: Wpis po otwarciu PDF
- **WHEN** operator na Windows wybiera „Drukuj…” dla 24 QSO na 18 naklejkach i jednej stronie
- **THEN** Dziennik ma wpis INFO `QSL labels: PDF opened: labels=18, qsos=24, pages=1`

#### Scenario: Wpis o błędzie
- **WHEN** drukowanie kończy się błędem
- **THEN** Dziennik ma wpis ERROR zaczynający się od `QSL labels: printing failed:` z przyczyną
