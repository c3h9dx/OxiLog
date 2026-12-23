# Spec Delta

## MODIFIED Requirements

### Requirement: Tabela wypełnia szerokość okna
Tabela QSO w oknach Log i Last QSO SHALL zajmować co najmniej całą szerokość okna. Gdy okno jest szersze niż suma szerokości kolumn, nadwyżka MUST być rozdzielona między kolumny bez ręcznej szerokości, proporcjonalnie do ich podstawowych szerokości, a nagłówki, tło wierszy i zaznaczenie MUST sięgać prawej krawędzi okna. Gdy okno jest węższe, kolumny MUST mieć szerokości ręczne albo podstawowe, a tabela MUST dać się przewijać w poziomie.

#### Scenario: Szerokie okno Log
- **GIVEN** okno Log szersze niż suma podstawowych szerokości kolumn, bez ręcznych szerokości
- **WHEN** użytkownik patrzy na listę QSO
- **THEN** ostatnia kolumna kończy się przy prawej krawędzi okna, bez pustego pasa, a zaznaczony wiersz jest podświetlony na całej szerokości

#### Scenario: Poszerzenie ramki
- **GIVEN** tryb jednookienkowy, ramka Last QSO z listą QSO, bez ręcznych szerokości
- **WHEN** użytkownik poszerza ramkę, przeciągając granicę z sąsiednią ramką
- **THEN** kolumny tabeli poszerzają się razem z ramką i nadal wypełniają ją do prawej krawędzi

#### Scenario: Wąskie okno
- **GIVEN** okno Log węższe niż suma podstawowych szerokości kolumn, bez ręcznych szerokości
- **WHEN** użytkownik przewija tabelę w poziomie
- **THEN** widać kolejne kolumny o podstawowych szerokościach

#### Scenario: Poszerzenie okna z ręczną szerokością
- **GIVEN** okno Log szersze niż suma szerokości kolumn, z komentarzem ustawionym ręcznie na 300 px
- **WHEN** użytkownik poszerza okno
- **THEN** komentarz nadal ma 300 px, pozostałe kolumny się poszerzają, a ostatnia kończy się przy prawej krawędzi okna

#### Scenario: Wszystkie kolumny ustawione ręcznie
- **GIVEN** okno Last QSO, w którym wszystkie widoczne kolumny mają ręczne szerokości o sumie mniejszej niż szerokość okna
- **WHEN** użytkownik zaznacza QSO
- **THEN** kolumny zachowują swoje szerokości, a podświetlenie wiersza sięga prawej krawędzi okna

### Requirement: Przywracanie domyślnych kolumn
Menu kolumn SHALL mieć polecenie przywracające domyślne kolumny i ich domyślne szerokości w tym oknie, w którym jest otwarte. Gdy okno ma domyślne kolumny i żadnej ręcznej szerokości, polecenie MUST być nieaktywne.

#### Scenario: Przywrócenie w Last QSO
- **GIVEN** zmienione kolumny w oknach Log i Last QSO
- **WHEN** użytkownik wybiera przywrócenie domyślnych kolumn w oknie Last QSO
- **THEN** Last QSO ma kolumny: czas UTC, znak, pasmo, emisja, operator, Profil QSO, polecenie jest nieaktywne, a kolumny okna Log się nie zmieniają

#### Scenario: Przywrócenie szerokości
- **GIVEN** domyślne kolumny w obu oknach i ręczna szerokość znaku w Log i w Last QSO
- **WHEN** użytkownik wybiera przywrócenie domyślnych kolumn w oknie Last QSO
- **THEN** znak w Last QSO ma domyślną szerokość, a w Log nadal ręczną

## ADDED Requirements

### Requirement: Zmiana szerokości kolumny
Przeciągnięcie lewym przyciskiem prawej krawędzi kolumny w nagłówku tabeli Log albo Last QSO SHALL zmieniać szerokość tej kolumny. W trakcie przeciągania krawędź MUST podążać za kursorem, także poza nagłówkiem, a kolumny na lewo od niej MUST NOT zmieniać szerokości. Puszczenie przycisku MUST ustalić ręczną szerokość kolumny. Nad krawędzią kursor MUST mieć kształt zmiany szerokości.

#### Scenario: Poszerzenie kolumny
- **GIVEN** okno Log węższe niż suma szerokości kolumn i kolumna znaku o szerokości 90 px
- **WHEN** użytkownik przeciąga jej prawą krawędź o 60 px w prawo
- **THEN** kolumna znaku ma 150 px w nagłówku i w wierszach, a pozostałe kolumny zachowują swoje szerokości

#### Scenario: Przeciąganie w szerokim oknie
- **GIVEN** okno Log szersze niż suma szerokości kolumn, bez ręcznych szerokości
- **WHEN** użytkownik przeciąga prawą krawędź pasma w prawo, nie puszczając przycisku
- **THEN** krawędź jest pod kursorem, kolumny na lewo stoją w miejscu, a kolumny na prawo zwężają się najwyżej do podstawowych szerokości

#### Scenario: Kursor poza nagłówkiem
- **GIVEN** rozpoczęte przeciąganie krawędzi kolumny
- **WHEN** użytkownik przesuwa kursor w dół nad wiersze i dalej w prawo, a potem puszcza przycisk
- **THEN** szerokość zmienia się do chwili puszczenia przycisku, a żadne QSO nie zostaje zaznaczone

#### Scenario: Last QSO bez znaku
- **GIVEN** puste pole znaku w New QSO
- **WHEN** użytkownik przeciąga krawędź kolumny w nagłówku Last QSO
- **THEN** szerokość kolumny się zmienia

### Requirement: Granice ręcznej szerokości
Ręczna szerokość kolumny SHALL mieścić się w granicach od 40 do 1000 px.

#### Scenario: Przeciągnięcie poza lewą krawędź kolumny
- **GIVEN** kolumna znaku o szerokości 90 px
- **WHEN** użytkownik przeciąga jej prawą krawędź o 200 px w lewo
- **THEN** kolumna ma 40 px i nadal da się chwycić jej krawędź

### Requirement: Krawędź kolumny a inne działania nagłówka
Naciśnięcie, przeciągnięcie i dwuklik na krawędzi kolumny MUST NOT sortować listy. Samo kliknięcie krawędzi bez przeciągnięcia MUST NOT ustalać ręcznej szerokości. Kliknięcie nagłówka poza krawędzią SHALL sortować listę w oknie Log jak dotąd, a prawy przycisk na krawędzi MUST otwierać menu kolumn.

#### Scenario: Przeciągnięcie bez sortowania
- **GIVEN** okno Log posortowane według czasu UTC
- **WHEN** użytkownik przeciąga krawędź kolumny znaku i puszcza przycisk nad nagłówkiem znaku
- **THEN** lista nadal jest posortowana według czasu UTC

#### Scenario: Kliknięcie krawędzi
- **GIVEN** okno Log bez ręcznych szerokości
- **WHEN** użytkownik klika krawędź kolumny znaku bez przesuwania kursora
- **THEN** żadna kolumna nie ma ręcznej szerokości, a sortowanie się nie zmienia

#### Scenario: Prawy przycisk na krawędzi
- **WHEN** użytkownik klika prawym przyciskiem krawędź kolumny
- **THEN** otwiera się menu kolumn tego okna

### Requirement: Domyślna szerokość jednej kolumny
Dwuklik na krawędzi kolumny SHALL usuwać jej ręczną szerokość. Szerokości pozostałych kolumn ustawionych ręcznie MUST NOT się zmieniać.

#### Scenario: Dwuklik na krawędzi
- **GIVEN** okno Log z ręczną szerokością znaku i komentarza
- **WHEN** użytkownik klika dwukrotnie krawędź kolumny znaku
- **THEN** znak ma domyślną szerokość, a komentarz zachowuje ręczną

### Requirement: Zapamiętanie szerokości kolumn
Ręczne szerokości SHALL być ustawieniem tej kopii programu, osobnym dla okien Log i Last QSO, wspólnym dla wszystkich logów, trybów Standard i Contest oraz obu trybów okien. MUST być zachowane po ponownym uruchomieniu i po ukryciu kolumny. Program MUST NOT zapisywać ich w logu.

#### Scenario: Ponowne uruchomienie
- **GIVEN** kolumna znaku ustawiona na 150 px w Log i na 70 px w Last QSO
- **WHEN** użytkownik uruchamia program ponownie i otwiera inny log
- **THEN** znak ma 150 px w Log i 70 px w Last QSO

#### Scenario: Ukrycie i ponowne pokazanie
- **GIVEN** kolumna komentarza w Log ustawiona na 300 px
- **WHEN** użytkownik odznacza komentarz w menu kolumn i zaznacza go ponownie
- **THEN** kolumna komentarza ma 300 px

#### Scenario: Wymiana w trybie Contest
- **GIVEN** numer odebrany ustawiony w trybie Contest na 60 px i niewybrany w trybie Standard
- **WHEN** użytkownik przechodzi do trybu Standard i wraca do Contest
- **THEN** numer odebrany ma 60 px

### Requirement: Błędne szerokości w pliku ustawień
Szerokość nieznanej kolumny i szerokość spoza dozwolonych granic SHALL być pominięta przy starcie, z wpisem WARN w Dzienniku, bez utraty pozostałych ustawień. Kolumna z pominiętą szerokością MUST mieć szerokość domyślną.

#### Scenario: Nieznana kolumna i szerokość poza granicami
- **GIVEN** plik ustawień z szerokościami okna Log: „xyz” 100, „call” 5 i „name” 200
- **WHEN** program startuje
- **THEN** imię ma 200 px, znak szerokość domyślną, a Dziennik ma wpisy WARN „Unknown column xyz for Log in the settings file; ignored” i „Invalid width of column call for Log in the settings file; using default”
