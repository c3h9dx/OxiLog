## ADDED Requirements

### Requirement: Wpis grupy bez odstępu
We wszystkich zawodach, w których grupa zaczyna się albo kończy numerem łączności, obie grupy SHALL przyjmować wpis bez odstępu między numerem a sąsiednim składnikiem, z zerami na początku numeru lub bez nich. Numerem MUST być cały nieprzerwany ciąg cyfr z tej strony grupy. Wpis z odstępem MUST działać jak dotychczas. Program MUST NOT zgadywać podziału między innymi składnikami.

#### Scenario: Numer i sekcja
- **GIVEN** zawody bez zapisu łącznego, z numerem i sekcją ACC w grupie odebranej
- **WHEN** operator zapisuje QSO z wpisem `004ACC`, `4ACC`, `004 ACC` albo `4 acc`
- **THEN** w każdym przypadku QSO ma numer odebrany 4 i tekst wymiany odebranej ACC

#### Scenario: Numer na końcu grupy
- **GIVEN** zawody z regionem i numerem w tej kolejności
- **WHEN** operator zapisuje QSO z odebraną grupą `MA015`
- **THEN** QSO ma numer odebrany 15 i tekst wymiany odebranej MA

#### Scenario: Niepełny kod
- **GIVEN** aktywne zawody PGA-TEST
- **WHEN** operator próbuje zapisać QSO z odebraną grupą `001KS1`
- **THEN** program nie zapisuje QSO, zachowuje wpis i wskazuje niepoprawny kod gminy w grupie odebranej

#### Scenario: Sam numer zamiast numeru i strefy
- **GIVEN** zawody z numerem i strefą CQ w grupie odebranej
- **WHEN** operator próbuje zapisać QSO z wpisem `0015`
- **THEN** program nie dzieli cyfr, nie zapisuje QSO i wskazuje brak strefy

### Requirement: Zapis własnej grupy
We wszystkich zawodach pole grupy nadawanej SHALL pokazywać proponowaną grupę w tej samej postaci, którą nadaje `{EXCH}`: z numerem dopełnionym zerami do trzech cyfr i ze składnikami oddzielonymi odstępem albo połączonymi, zależnie od definicji. Poprawka operatora MUST pozostać w polu tak, jak ją wpisał, a `{EXCH}` MUST nadać ją w zapisie zawodów.

#### Scenario: Zapis łączny
- **GIVEN** aktywne zawody PGA-TEST, powiat w profilu `EL09` i największy nadany numer 3
- **WHEN** operator zaczyna QSO i wysyła komunikat „{CALL} {RST} {EXCH}” do SP8OOB
- **THEN** pole grupy nadawanej zawiera `004EL09`, a program wysyła „SP8OOB 599 004EL09”

#### Scenario: Zapis z odstępem
- **GIVEN** zawody z numerem i sekcją bez zapisu łącznego, sekcja ACC i największy nadany numer 3
- **WHEN** operator zaczyna QSO i wysyła `{EXCH}`
- **THEN** pole grupy nadawanej zawiera `004 ACC`, a program wysyła „004 ACC”

#### Scenario: Poprawka operatora
- **GIVEN** zawody z numerem i sekcją bez zapisu łącznego
- **WHEN** operator wpisuje w grupie nadawanej `7ACC` i wysyła `{EXCH}`
- **THEN** pole nadal zawiera `7ACC`, a program wysyła „007 ACC”

## MODIFIED Requirements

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
- **THEN** jedno pole nadawane zawiera „MA 015”; po poprawnym zapisie następne QSO otrzymuje „MA 016”

#### Scenario: Błąd w drugim składniku
- **WHEN** operator wpisuje „MA XYZ” przy definicji wymagającej regionu i numeru, a następnie próbuje zapisać QSO
- **THEN** formularz zachowuje wpis, wskazuje niepoprawny numer w grupie i nie zużywa numeru nadawanego
