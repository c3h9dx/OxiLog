# callbook Specification

## Purpose

Określa sprawdzanie znaku korespondenta w callbookach QRZ.com i HamQTH podczas wpisywania QSO: kiedy program pyta callbook, w jakiej kolejności korzysta ze źródeł, które pola uzupełnia i jak obsługuje błędy.

## Requirements

### Requirement: Sprawdzenie znaku po wyjściu z pola
Gdy w układzie Standard okna New QSO użytkownik opuści niepuste pole znaku korespondenta, a co najmniej jeden callbook jest włączony, program SHALL sprawdzić ten znak w callbooku w tle. W układzie Contest program MUST NOT sprawdzać znaków w callbooku.

#### Scenario: Wyjście Tabem z pola znaku
- **GIVEN** włączony HamQTH i układ Standard
- **WHEN** użytkownik wpisuje znak DL1ABC i naciska Tab
- **THEN** program sprawdza DL1ABC w HamQTH, a kursor od razu przechodzi do kolejnego pola

#### Scenario: Układ Contest
- **GIVEN** włączony HamQTH i układ Contest
- **WHEN** użytkownik wpisuje znak DL1ABC i przechodzi do pola wymiany
- **THEN** program nie łączy się z HamQTH

### Requirement: Kolejność callbooków
Program SHALL pytać najpierw QRZ.com, a HamQTH tylko wtedy, gdy QRZ.com jest wyłączony, nie zna znaku albo zapytanie do niego się nie powiodło. Gdy żaden włączony callbook nie zna znaku, pola New QSO MUST pozostać bez zmian.

#### Scenario: Znak nieznany w QRZ.com
- **GIVEN** włączone QRZ.com i HamQTH, a QRZ.com nie zna znaku SP9XYZ
- **WHEN** program sprawdza SP9XYZ
- **THEN** program pyta HamQTH i uzupełnia pola danymi z HamQTH

### Requirement: Uzupełnianie pustych pól
Wynik z callbooka SHALL uzupełniać w New QSO tylko puste pola: imię, QTH i lokator korespondenta. Pole wpisane przez użytkownika MUST NOT być zmienione. Lokator z callbooka MUST spełniać zasady pola lokatora; niepoprawny lokator jest pomijany.

#### Scenario: Wpisane imię
- **GIVEN** użytkownik wpisał imię „Hans”, a pola QTH i lokatora są puste
- **WHEN** callbook zwraca imię „Johann”, QTH „Berlin” i lokator JO62QM
- **THEN** imię pozostaje „Hans”, a QTH to „Berlin” i lokator JO62QM

### Requirement: Wynik dla nieaktualnego znaku
Program SHALL pominąć wynik, który przyszedł dla znaku innego niż bieżący w polu znaku New QSO, albo po zapisaniu albo wyczyszczeniu QSO. Wynik MUST NOT zmieniać zapisanego QSO.

#### Scenario: Zapis przed odpowiedzią
- **GIVEN** użytkownik wpisał znak DL1ABC i opuścił pole, a callbook jeszcze nie odpowiedział
- **WHEN** użytkownik zapisuje QSO Enterem, a potem przychodzi wynik dla DL1ABC
- **THEN** zapisane QSO i puste pola nowego QSO pozostają bez zmian

### Requirement: Pamięć podręczna callbooka
Program SHALL zapamiętać w pamięci, do końca sesji, wynik sprawdzenia każdego znaku, także „nie znaleziono”. Ponowne sprawdzenie tego samego znaku MUST korzystać z pamięci bez łączenia się z callbookiem. Zmiana danych logowania albo przełącznika callbooka MUST wyczyścić pamięć.

#### Scenario: Drugie QSO z tym samym znakiem
- **GIVEN** program sprawdził już DL1ABC w tej sesji
- **WHEN** użytkownik wpisuje DL1ABC w kolejnym QSO i opuszcza pole znaku
- **THEN** pola uzupełniają się bez łączenia z callbookiem

### Requirement: Sekcje callbooków w Ustawieniach
Karta „Serwisy” w Ustawieniach SHALL mieć sekcje QRZ.com i HamQTH. Każda sekcja ma przełącznik, login i hasło. Sekcja QRZ.com SHALL informować, że pełne dane wymagają subskrypcji XML w QRZ.com.

#### Scenario: Włączenie HamQTH
- **WHEN** użytkownik włącza HamQTH i wpisuje login i hasło na karcie Serwisy
- **THEN** kolejne sprawdzenie znaku korzysta z HamQTH, bez ponownego uruchamiania programu

### Requirement: Sesja callbooka
Program SHALL logować się do callbooka przy pierwszym sprawdzeniu znaku i używać otrzymanej sesji do kolejnych zapytań. Gdy sesja wygaśnie, program MUST zalogować się ponownie i powtórzyć zapytanie jeden raz.

#### Scenario: Wygasła sesja
- **GIVEN** sesja HamQTH wygasła
- **WHEN** program sprawdza znak
- **THEN** program loguje się ponownie, powtarza zapytanie i uzupełnia pola

### Requirement: Błędy callbooka
Nieudane sprawdzenie znaku SHALL NOT wyświetlać okien z komunikatem ani blokować wpisywania QSO. Program MUST NOT ponawiać automatycznie nieudanego sprawdzenia. Odrzucone dane logowania wstrzymują callbook według zasad serwisów internetowych.

#### Scenario: Brak sieci
- **GIVEN** włączony HamQTH i brak dostępu do internetu
- **WHEN** użytkownik wpisuje znak i opuszcza pole
- **THEN** pola pozostają bez zmian, bez okna z komunikatem, a QSO można zapisać

### Requirement: Wpisy callbooka w Dzienniku
OxiLog SHALL dodawać wpisy: DEBUG przy każdym sprawdzeniu znaku (callbook, znak, wynik, czy z pamięci), INFO przy zalogowaniu do callbooka, WARN przy nieudanym sprawdzeniu (callbook, przyczyna) i z komunikatem callbooka po zalogowaniu (np. brak subskrypcji XML w QRZ.com) oraz ERROR przy odrzuconych danych logowania. Wpisy MUST NOT zawierać hasła ani klucza sesji.

#### Scenario: Nieudane sprawdzenie
- **GIVEN** włączony QRZ.com, którego serwer odpowiada błędem
- **WHEN** program sprawdza znak
- **THEN** Dziennik ma wpis WARN z nazwą QRZ.com i przyczyną, bez klucza sesji

### Requirement: Dane z callbooka w Dzienniku
Wpis DEBUG o wyniku sprawdzenia SHALL podawać pola imienia, QTH i lokatora pod nazwami z odpowiedzi serwisu i z wartościami tak, jak przyszły. Wpisy DEBUG callbooka nie są tłumaczone. Po uzupełnieniu formularza OxiLog SHALL dodać wpis DEBUG z uzupełnionymi polami i pominiętym niepoprawnym lokatorem, a przy wyniku pominiętym jako nieaktualny wpis DEBUG o pominięciu. Wpisy MUST NOT zawierać innych danych z odpowiedzi serwisu (adresu, e-maila, roku urodzenia).

#### Scenario: Dane z callbooka w trybie debug
- **GIVEN** program uruchomiony z `--debug` i włączony HamQTH
- **WHEN** HamQTH zwraca dla OK2CQR `nick` „Petr”, `qth` „Neratovice” i `grid` „jo70gg”
- **THEN** Dziennik ma wpis DEBUG `nick="Petr" qth="Neratovice" grid="jo70gg"` i wpis z uzupełnionymi polami, bez adresu, e-maila i klucza sesji
