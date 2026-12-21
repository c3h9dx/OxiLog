## MODIFIED Requirements

### Requirement: Azymut do korespondenta w New QSO
W układzie Standard okno New QSO SHALL pokazywać przy lokatorze azymut krótkiej drogi. W Contest nagłówek MUST pokazywać po lewej Profil QSO, po prawej azymuty SP i LP w stopniach oraz odległość SP w km. Dane MUST aktualizować się według pozycji używanych przez Mapę, również przy zamkniętej mapie. Pozycja przybliżona MUST być oznaczona „≈”. Gdy brakuje pozycji, program MUST ukryć wynik.

#### Scenario: Wpisanie lokatora
- **GIVEN** aktywny Profil QSO z lokatorem JO90, okno Mapa zamknięte
- **WHEN** użytkownik wpisuje w New QSO lokator korespondenta JO62
- **THEN** obok pola lokatora widać azymut około 300°

#### Scenario: Niepełny lokator
- **GIVEN** aktywny Profil QSO z lokatorem JO90
- **WHEN** użytkownik wpisuje w polu lokatora korespondenta tylko „JO6”
- **THEN** obok pola lokatora nie ma azymutu

#### Scenario: Nagłówek zawodów
- **GIVEN** Contest, profil z JO90 i korespondent z pozycją w środku JO62
- **WHEN** okno wyświetla trasę
- **THEN** po prawej są wartości około SP 300°, LP 120° i 471 km, a po lewej pozostaje nazwa profilu

### Requirement: Układ Contest
New QSO w Contest SHALL pokazywać w drugim wierszu znak, RST nadany, grupę nadawaną, RST odebrany i grupę odebraną, w tej kolejności, z uwzględnieniem pól przewidzianych w zawodach. Trzeci wiersz MUST zawierać częstotliwość, pasmo, emisję i przyciski radiowe Run oraz S&P, a czwarty przyciski F1–F8 aktywnego trybu. Domyślne RST MUST wynosić 599 dla CW i emisji cyfrowych oraz 59 dla fonii i wracać do tych wartości po zapisie.

#### Scenario: Raporty po zapisie
- **GIVEN** układ Contest, emisja CW, RST odebrany zmieniony na 579
- **WHEN** użytkownik zapisuje QSO
- **THEN** pola RST pokazują 599 i 599, a kursor jest w polu znaku

### Requirement: Spacja w układzie Contest
Spacja w znaku SHALL przenosić fokus bezpośrednio do grupy odebranej, również przy pustym RST. W obu grupach spacja MUST wpisywać odstęp. Tab MUST przechodzić po widocznych polach drugiego wiersza w kolejności od lewej do prawej, a z ostatniego wracać do znaku.

#### Scenario: Przejście do wymiany
- **GIVEN** układ Contest, kursor w polu znaku z wpisanym DL1ABC
- **WHEN** użytkownik naciska Spację
- **THEN** kursor przechodzi do pola odebranej wymiany, niezależnie od wartości RST odebranego

#### Scenario: Wpis całej grupy
- **WHEN** operator przechodzi ze znaku spacją, wpisuje „MA 001” w grupie odebranej i naciska Tab
- **THEN** całe „MA 001” pozostaje w jednym polu, fokus wraca do znaku, a QSO nadal czeka na zapis

### Requirement: Pola wymiany według definicji zawodów
Każdy kierunek wymiany SHALL mieć jedno edytowalne pole grupy obejmujące składniki poza RST w kolejności z definicji zawodów dla danej stacji. Własna grupa MUST pobierać wartości z pól profilu wskazanych w definicji i kolejny numer tylko dla składnika Serial. Operator MAY poprawić podpowiedź. Brak lub błąd składnika MUST wstrzymać zapis i wskazać grupę oraz składnik. Podpowiedź strefy odbieranej MAY pochodzić z rozpoznania znaku.

#### Scenario: Pola CQ WW
- **GIVEN** tryb Contest w CQ WW DX CW
- **WHEN** użytkownik wpisuje znak JA1ABC
- **THEN** w drugim wierszu ostatnia jest grupa odebrana z edytowalną podpowiedzią 25

#### Scenario: Brak wymiany
- **GIVEN** tryb Contest w SP DX dla stacji spoza Polski, wpisany znak SP9ABC i puste województwo
- **WHEN** użytkownik próbuje zapisać QSO
- **THEN** program nie zapisuje QSO i wskazuje brak województwa w grupie odebranej

#### Scenario: Wymiana IARU HF zamiast podpowiedzi strefy
- **GIVEN** tryb Contest w IARU HF i podpowiedź strefy 28 dla niemieckiego znaku
- **WHEN** operator wpisuje odebrany skrót DARC i zapisuje QSO
- **THEN** QSO zostaje zapisane z wymianą DARC, a oznaczenie mnożnika wynika z DARC

#### Scenario: Grupa z profilu i licznika
- **GIVEN** definicja wymaga regionu i numeru w tej kolejności, profil ma region MA, a największy nadany numer to 14
- **WHEN** operator zaczyna QSO
- **THEN** jedno pole nadawane zawiera „MA 15”; po poprawnym zapisie następne QSO otrzymuje „MA 16”

#### Scenario: Błąd w drugim składniku
- **WHEN** operator wpisuje „MA XYZ” przy definicji wymagającej regionu i numeru, a następnie próbuje zapisać QSO
- **THEN** formularz zachowuje wpis, wskazuje niepoprawny numer w grupie i nie zużywa numeru nadawanego

## ADDED Requirements

### Requirement: Rozdzielenie numeru i tekstu wymiany przy zapisie QSO

Z każdej grupy program SHALL zapisać składnik typu Serial jako liczbę w kolumnie `stx` dla nadanej lub `srx` dla odebranej. Pozostałe składniki grupy MUST trafić w kolejności z definicji, oddzielone spacjami, do odpowiedniej kolumny `stx_string` lub `srx_string`. RST jest osobnym raportem. Brak składników danego rodzaju MUST dać NULL w odpowiedniej kolumnie.

#### Scenario: Region i numer w obie strony
- **GIVEN** definicja przewiduje region i numer w obu kierunkach
- **WHEN** operator zapisuje nadaną grupę „MA 015” i odebraną „CA 007”
- **THEN** rekord QSO zawiera `stx=15`, `stx_string='MA'`, `srx=7`, `srx_string='CA'`

#### Scenario: Numer nadany i strefa odebrana
- **GIVEN** definicja wymaga nadania numeru i odebrania strefy
- **WHEN** operator zapisuje grupę nadaną „015” i odebraną „25”
- **THEN** rekord QSO zawiera `stx=15`, `stx_string=NULL`, `srx=NULL`, `srx_string='25'`
