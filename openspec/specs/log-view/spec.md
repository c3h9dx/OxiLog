# log-view Specification

## Purpose

Określa okna przeglądania łączności: Log z sortowaniem, wyszukiwaniem i filtrowaniem, Last QSO dla stacji wpisanej w New QSO oraz Edycję QSO otwieraną z tych okien.

## Requirements

### Requirement: Lista QSO w oknie Log
Okno Log SHALL pokazywać QSO otwartego logu w tabeli z kolumnami wybranymi przez użytkownika. Domyślnie MUST to być: czas UTC, znak, częstotliwość, pasmo, emisja, RST nadany, RST odebrany, lokator korespondenta, imię korespondenta, QTH korespondenta, operator, znak stacji, lokator stacji, Profil QSO. Pola nadpisane w QSO MUST być wyróżnione. Okno MUST pokazywać liczbę QSO spełniających bieżące kryteria.

#### Scenario: Nowe QSO na liście
- **GIVEN** otwarte okno Log
- **WHEN** użytkownik zapisuje QSO w New QSO
- **THEN** QSO pojawia się w oknie Log bez ręcznego odświeżania, a liczba QSO rośnie o jeden

#### Scenario: Imię i QTH w tabeli
- **GIVEN** domyślne kolumny i zapisane QSO z imieniem „Hans” i QTH „Berlin”
- **WHEN** użytkownik otwiera okno Log
- **THEN** wiersz QSO ma w kolumnach imienia i QTH wartości „Hans” i „Berlin”, a kliknięcie nagłówka kolumny imienia sortuje listę według imienia

### Requirement: Sortowanie po kolumnach
Kliknięcie nagłówka kolumny w oknie Log SHALL sortować listę według tej kolumny; ponowne kliknięcie MUST odwracać kierunek. Domyślnie lista jest posortowana według czasu UTC, od najnowszych.

#### Scenario: Sortowanie według znaku
- **WHEN** użytkownik klika nagłówek kolumny Znak
- **THEN** QSO są ułożone alfabetycznie według znaku, a nagłówek pokazuje kierunek sortowania

### Requirement: Wyszukiwanie
Okno Log SHALL mieć pole wyszukiwania, które zawęża listę do QSO, których znak korespondenta zawiera wpisany tekst, bez względu na wielkość liter.

#### Scenario: Wyszukanie fragmentu znaku
- **GIVEN** log z QSO ze stacjami DL1ABC, SP9ABC i OK1XYZ
- **WHEN** użytkownik wpisuje „abc” w pole wyszukiwania
- **THEN** lista pokazuje QSO z DL1ABC i SP9ABC

### Requirement: Filtrowanie
Okno Log SHALL pozwalać filtrować QSO według pasma, emisji, Profilu QSO, operatora i zakresu dat UTC. Filtry MUST łączyć się ze sobą i z wyszukiwaniem (wszystkie warunki naraz) i MUST dać się wyczyścić jednym poleceniem.

#### Scenario: Filtr pasma i emisji
- **GIVEN** log z QSO na 20M i 40M w CW i SSB
- **WHEN** użytkownik ustawia filtr pasma 20M i emisji CW
- **THEN** lista pokazuje tylko QSO na 20M w CW

#### Scenario: Wyczyszczenie filtrów
- **GIVEN** ustawione filtry i tekst wyszukiwania
- **WHEN** użytkownik wybiera polecenie czyszczenia filtrów
- **THEN** lista pokazuje wszystkie QSO logu

### Requirement: Wydajność listy
Okno Log SHALL płynnie przewijać, sortować i filtrować log zawierający 100 000 QSO.

#### Scenario: Duży log
- **GIVEN** log ze 100 000 QSO
- **WHEN** użytkownik zmienia sortowanie albo wpisuje tekst wyszukiwania
- **THEN** lista odświeża się w czasie krótszym niż 0,5 s, a przewijanie pozostaje płynne

### Requirement: Okno Last QSO
Okno Last QSO SHALL pokazywać wyłącznie QSO ze stacją, której znak jest wpisany w New QSO, od najnowszych, w tabeli z kolumnami wybranymi przez użytkownika. Domyślnie MUST to być: czas UTC, znak, pasmo, emisja, operator, Profil QSO. Lista MUST aktualizować się podczas wpisywania znaku; dla pustego znaku okno MUST NOT pokazywać żadnych QSO. Nagłówek tabeli MUST być widoczny zawsze, także bez QSO.

#### Scenario: Wcześniejsze łączności ze stacją
- **GIVEN** log z trzema QSO ze stacją DL1ABC
- **WHEN** użytkownik wpisuje DL1ABC w New QSO
- **THEN** okno Last QSO pokazuje te trzy QSO

#### Scenario: Domyślne kolumny Last QSO
- **GIVEN** tryb Standard i plik ustawień bez wybranych kolumn
- **WHEN** użytkownik wpisuje w New QSO znak stacji z wcześniejszymi QSO
- **THEN** tabela Last QSO ma kolejno kolumny: czas UTC, znak, pasmo, emisja, operator, Profil QSO, a tabela Log ma swoje 14 domyślnych kolumn

#### Scenario: Nagłówek przy pustym znaku
- **GIVEN** otwarty log i puste pole znaku w New QSO
- **WHEN** użytkownik patrzy na okno Last QSO
- **THEN** widać nagłówek z wybranymi kolumnami, a pod nim podpowiedź o wpisaniu znaku

#### Scenario: Nagłówek bez wcześniejszych łączności
- **GIVEN** log bez QSO ze stacją OK1XYZ
- **WHEN** użytkownik wpisuje OK1XYZ w New QSO
- **THEN** okno Last QSO pokazuje nagłówek z wybranymi kolumnami i żadnych QSO

### Requirement: Edycja QSO z listy
Dwukrotne kliknięcie QSO w oknie Log, Last QSO albo Łączności dyplomu SHALL otwierać okno Edycja QSO, w którym można zmienić pola łączności, moc i Profil QSO, a w QSO bez profilu także dane stacji. Edycja MUST stosować reguły zapisu QSO i danych stacji. W trybie jednookienkowym Edycja QSO MUST otwierać się jako okno dialogowe nad ramkami, a w trybie wielookienkowym jako osobne okno systemowe. Okno z Edycją QSO MUST być na wierzchu, także gdy QSO otwarto z innego okna systemowego.

#### Scenario: Cofnięcie nadpisania w Edycji QSO
- **GIVEN** QSO w profilu „Dom” z lokatorem stacji z importu, innym niż w profilu
- **WHEN** użytkownik wybiera w Edycji QSO profil „Wakacje” i zapisuje QSO
- **THEN** QSO dziedziczy lokator z profilu „Wakacje”, a wyróżnienie znika w oknie Log

#### Scenario: Dane stacji w Edycji QSO
- **GIVEN** jedno QSO w profilu „Dom” i jedno bez profilu
- **WHEN** użytkownik otwiera każde z nich w Edycji QSO
- **THEN** w pierwszym dane stacji są tylko do odczytu, a moc edytowalna, w drugim edytowalne są dane stacji i moc

#### Scenario: Edycja QSO w trybie jednookienkowym
- **GIVEN** tryb jednookienkowy, ramki New QSO i Log
- **WHEN** użytkownik klika dwukrotnie QSO w oknie Log
- **THEN** Edycja QSO otwiera się jako okno dialogowe nad ramkami, a układ ramek się nie zmienia

#### Scenario: Edycja QSO z okna Łączności dyplomu
- **GIVEN** tryb jednookienkowy i okno Łączności dyplomu nad oknem głównym
- **WHEN** użytkownik klika dwukrotnie QSO w oknie Łączności dyplomu
- **THEN** okno główne z Edycją tego QSO jest na wierzchu

### Requirement: Last QSO w trybie Contest
W trybie Contest okno Last QSO SHALL pokazywać wyłącznie QSO z wpisaną stacją z aktywnego profilu zawodów.

#### Scenario: QSO spoza zawodów
- **GIVEN** tryb Contest z profilem „CQWW CW 2026”, w logu QSO z DL1ABC z profilu „Dom” i jedno z profilu zawodów
- **WHEN** użytkownik wpisuje DL1ABC w New QSO
- **THEN** Last QSO pokazuje tylko QSO z profilu zawodów

### Requirement: Log w trybie Contest
Po wejściu w tryb Contest okno Log SHALL filtrować po profilu zawodów i pokazywać kolumny numerów oraz wymiany nadanej i odebranej. Do wyjścia z trybu Contest filtr Profilu QSO MUST być zablokowany, także dla polecenia czyszczenia filtrów. Po powrocie do trybu Standard program MUST przywrócić filtry i kolumny sprzed wejścia.

#### Scenario: Filtr po wejściu w zawody
- **GIVEN** log z QSO z profili „Dom” i „CQWW CW 2026”
- **WHEN** użytkownik wchodzi w tryb Contest z profilem „CQWW CW 2026”
- **THEN** okno Log pokazuje tylko QSO z „CQWW CW 2026” z kolumnami numerów i wymiany

#### Scenario: Zablokowany filtr profilu
- **GIVEN** tryb Contest z profilem „CQWW CW 2026”
- **WHEN** użytkownik otwiera filtry okna Log
- **THEN** wybór Profilu QSO pokazuje „CQWW CW 2026” i jest nieaktywny

#### Scenario: Czyszczenie filtrów w zawodach
- **GIVEN** tryb Contest z profilem „CQWW CW 2026” oraz ustawiony filtr pasma 20M i tekst wyszukiwania
- **WHEN** użytkownik wybiera polecenie czyszczenia filtrów
- **THEN** lista pokazuje wszystkie QSO z „CQWW CW 2026”, a filtr Profilu QSO pozostaje ustawiony na ten profil

#### Scenario: Powrót do trybu Standard
- **GIVEN** przed wejściem w zawody filtr Profilu QSO ustawiony na „Dom”, a w trybie Contest dodatkowo filtr pasma 40M
- **WHEN** użytkownik przełącza na tryb Standard
- **THEN** filtr Profilu QSO wskazuje „Dom”, filtra pasma nie ma, a wybór Profilu QSO jest znów aktywny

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

### Requirement: Wybór kolumn tabeli QSO
Kliknięcie prawym przyciskiem myszy nagłówka tabeli w oknie Log albo Last QSO SHALL otwierać menu kontekstowe z polem wyboru przy każdej dostępnej kolumnie. Zaznaczone MUST być kolumny widoczne w tabeli. Zmiana zaznaczenia MUST działać od razu, bez zamykania menu. Kliknięcie prawym przyciskiem poza nagłówkiem MUST NOT otwierać menu.

#### Scenario: Ukrycie kolumny
- **GIVEN** okno Log z domyślnymi kolumnami, szersze niż ich suma
- **WHEN** użytkownik klika prawym przyciskiem nagłówek i odznacza QTH korespondenta
- **THEN** kolumna QTH znika z tabeli, pozostałe wypełniają szerokość okna, a menu pozostaje otwarte

#### Scenario: Prawy przycisk na wierszu
- **GIVEN** okno Log z listą QSO
- **WHEN** użytkownik klika prawym przyciskiem wiersz QSO
- **THEN** menu kolumn się nie otwiera

#### Scenario: Nagłówek w Last QSO bez znaku
- **GIVEN** puste pole znaku w New QSO
- **WHEN** użytkownik klika prawym przyciskiem nagłówek w oknie Last QSO i zaznacza częstotliwość
- **THEN** nagłówek od razu pokazuje kolumnę częstotliwości

### Requirement: Położenie i zamykanie menu kolumn
Menu kolumn SHALL otwierać się przy kursorze i mieścić się w całości w oknie systemowym; gdy pozycji jest więcej niż miejsca, MUST dać się przewijać. MUST zamykać się klawiszem Esc i kliknięciem poza nim. Esc zamykający menu MUST NOT czyścić New QSO ani przerywać nadawania CW.

#### Scenario: Niska ramka Last QSO
- **GIVEN** tryb jednookienkowy i ramka Last QSO niższa niż menu
- **WHEN** użytkownik klika prawym przyciskiem jej nagłówek
- **THEN** menu może wyjść poza ramkę, mieści się w oknie głównym, a po przewinięciu widać jego ostatnią pozycję

#### Scenario: Zamknięcie menu klawiszem Esc
- **GIVEN** znak wpisany w New QSO i otwarte menu kolumn w oknie Last QSO
- **WHEN** użytkownik naciska Esc w oknie systemowym z tym menu
- **THEN** menu się zamyka, a znak w New QSO zostaje

### Requirement: Dostępne kolumny
Menu kolumn SHALL zawierać wszystkie obsługiwane przez program dane QSO, w tym wszystkie pola Profilu QSO, w grupach z nagłówkami. Kolejność kolumn w tabeli MUST być stała i zgodna z kolejnością w menu, niezależnie od kolejności zaznaczania. Nazwy pól stacji MUST różnić się od nazw takich samych pól korespondenta. Menu MUST NOT zawierać pól dodatkowych ADIF, których program nie obsługuje.

#### Scenario: Zawartość menu
- **WHEN** użytkownik otwiera menu kolumn w oknie Log albo Last QSO
- **THEN** menu ma kolejno grupy:
  - Łączność: czas UTC, znak, częstotliwość, pasmo, emisja, RST nadany, RST odebrany, pasmo odbioru, częstotliwość odbioru, propagacja, satelita, moc, SFI, indeks K, indeks A
  - Korespondent: lokator, imię, QTH, lokatory graniczne, stan, hrabstwo, DXCC, kontynent, strefa CQ, strefa ITU, SOTA, POTA, WWFF, IOTA, komentarz
  - Potwierdzenia i wysyłka: LoTW, eQSL i karta QSL otrzymane oraz LoTW, eQSL i Club Log wysłane
  - Operator i Profil QSO: operator, znak stacji, identyfikator zawodów, lokator, lokatory graniczne, QTH, DXCC, strefa CQ, strefa ITU, województwo, powiat, SOTA, POTA, WWFF, IOTA, inny program i jego referencja, nazwa Profilu QSO
  - Wymiana w zawodach: numer nadany, numer odebrany, wymiana nadana, wymiana odebrana

#### Scenario: Kolejność po dodaniu kolumny
- **GIVEN** okno Last QSO z domyślnymi kolumnami
- **WHEN** użytkownik zaznacza częstotliwość
- **THEN** kolumna częstotliwości pojawia się między znakiem a pasmem

#### Scenario: QTH stacji i korespondenta
- **GIVEN** QSO z QTH korespondenta „Berlin” w profilu z QTH „Kraków”
- **WHEN** użytkownik zaznacza oba QTH w oknie Log
- **THEN** wiersz ma „Berlin” i „Kraków” w kolumnach o różnych nazwach

### Requirement: Wartości w kolumnach
Kolumny pól stacji SHALL pokazywać wartości obowiązujące w QSO: nadpisanie, a gdy go brak, wartość z Profilu QSO. Nadpisanie MUST być wyróżnione w każdej z tych kolumn. Kolumna potwierdzenia MUST pokazywać datę otrzymania, a bez daty tekst „otrzymane”; brak potwierdzenia to pusta komórka. Kolumna wysłania MUST pokazywać stan, a przy stanie „wysłane” także znaną datę. Pusta wartość MUST dawać pustą komórkę.

#### Scenario: Zmiana pola w profilu
- **GIVEN** widoczna w Log kolumna referencji SOTA stacji i QSO dziedziczące ją z profilu „Dom”
- **WHEN** użytkownik zmienia referencję SOTA w profilu „Dom”
- **THEN** kolumna pokazuje nową referencję bez ponownego otwierania logu

#### Scenario: Nadpisane QTH stacji
- **GIVEN** QSO z importu, którego QTH stacji nadpisuje wartość z profilu
- **WHEN** użytkownik zaznacza kolumnę QTH stacji
- **THEN** komórka pokazuje wartość z QSO z wyróżnieniem

#### Scenario: Potwierdzenie i wysłanie LoTW
- **GIVEN** QSO wysłane do LoTW 2026-05-01 i potwierdzone w LoTW 2026-05-03
- **WHEN** użytkownik zaznacza obie kolumny LoTW
- **THEN** jedna pokazuje stan „wysłane” z datą 2026-05-01, a druga datę 2026-05-03

### Requirement: Niezależny wybór kolumn w Log i Last QSO
Wybór kolumn w oknie Log i w oknie Last QSO SHALL być niezależny: zmiana w jednym oknie MUST NOT zmieniać kolumn drugiego.

#### Scenario: Zmiana tylko w Last QSO
- **GIVEN** okna Log i Last QSO z domyślnymi kolumnami
- **WHEN** użytkownik odznacza operatora w oknie Last QSO
- **THEN** Last QSO nie ma kolumny operatora, a Log nadal ją pokazuje

### Requirement: Co najmniej jedna kolumna
Każda tabela QSO SHALL zawsze mieć co najmniej jedną wybraną kolumnę. Gdy wybrana jest tylko jedna, jej pole wyboru MUST być nieaktywne.

#### Scenario: Ostatnia wybrana kolumna
- **GIVEN** menu kolumn okna Last QSO z wybranym tylko znakiem
- **WHEN** użytkownik próbuje odznaczyć znak
- **THEN** znak pozostaje zaznaczony i widoczny w tabeli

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

### Requirement: Sortowanie według dodanych kolumn
Kliknięcie nagłówka lewym przyciskiem w oknie Log SHALL sortować według każdej dostępnej kolumny. Kolumny liczbowe MUST być sortowane według liczb, a potwierdzenia i wysłania według dat.

#### Scenario: Sortowanie według mocy
- **GIVEN** widoczna kolumna mocy i QSO z mocą 5, 100 i 20 W
- **WHEN** użytkownik klika lewym przyciskiem nagłówek mocy
- **THEN** QSO są w kolejności 5, 20, 100 W

### Requirement: Sortowanie po ukryciu kolumny
Gdy użytkownik ukrywa w oknie Log kolumnę, według której lista jest posortowana, program SHALL przywrócić domyślne sortowanie: według czasu UTC, od najnowszych. Ukrycie innej kolumny MUST NOT zmieniać sortowania. Ukrycie kolumny MUST NOT zmieniać filtrów ani wyszukiwania.

#### Scenario: Ukrycie kolumny sortowania
- **GIVEN** okno Log posortowane według imienia, z filtrem pasma 20M
- **WHEN** użytkownik odznacza kolumnę imienia
- **THEN** lista jest posortowana według czasu UTC od najnowszych, a filtr pasma 20M nadal działa

#### Scenario: Ukrycie innej kolumny
- **GIVEN** okno Log posortowane według znaku
- **WHEN** użytkownik odznacza kolumnę imienia
- **THEN** lista nadal jest posortowana według znaku

#### Scenario: Ukrycie w trybie Contest
- **GIVEN** okno Log posortowane według imienia przed wejściem w tryb Contest
- **WHEN** użytkownik odznacza kolumnę imienia w trybie Contest i wraca do trybu Standard
- **THEN** lista jest posortowana według czasu UTC od najnowszych

### Requirement: Wybrane kolumny w trybie Contest
Wybór kolumn SHALL być wspólny dla trybów Standard i Contest. W trybie Contest obie tabele MUST zawsze pokazywać na końcu numer nadany, numer odebrany, wymianę nadaną i wymianę odebraną; ich pola wyboru są wtedy zaznaczone i nieaktywne. Wejście w tryb Contest MUST NOT zmieniać zapisanego wyboru.

#### Scenario: Last QSO w zawodach
- **GIVEN** domyślne kolumny Last QSO i tryb Contest z aktywnym profilem zawodów
- **WHEN** użytkownik wpisuje znak stacji, z którą ma QSO w tych zawodach
- **THEN** tabela Last QSO pokazuje sześć domyślnych kolumn, a za nimi numery oraz wymianę nadaną i odebraną

#### Scenario: Zmiana kolumn w zawodach
- **GIVEN** tryb Contest i kolumny wymiany niewybrane w trybie Standard
- **WHEN** użytkownik odznacza w oknie Log QTH korespondenta i wraca do trybu Standard
- **THEN** okno Log nie ma kolumny QTH ani kolumn numerów i wymiany

#### Scenario: Wymiana w trybie Standard
- **GIVEN** tryb Standard i QSO z numerem odebranym 15
- **WHEN** użytkownik zaznacza w oknie Log numer odebrany
- **THEN** kolumna z wartością 15 pojawia się na końcu tabeli

### Requirement: Zapamiętanie wybranych kolumn
Wybór kolumn obu okien SHALL być ustawieniem tej kopii programu, wspólnym dla wszystkich logów i obu trybów okien, i MUST być zachowany po ponownym uruchomieniu. Program MUST NOT zapisywać go w logu. Nieznana nazwa kolumny w pliku ustawień MUST być pominięta z wpisem WARN w Dzienniku, bez utraty pozostałych ustawień. Gdy dla okna nie zostaje żadna znana kolumna, MUST ono dostać kolumny domyślne.

#### Scenario: Ponowne uruchomienie
- **GIVEN** odznaczony operator w Last QSO i odznaczone QTH w Log
- **WHEN** użytkownik uruchamia program ponownie i otwiera inny log
- **THEN** Last QSO nie ma kolumny operatora, a Log kolumny QTH

#### Scenario: Nieznana kolumna w pliku ustawień
- **GIVEN** plik ustawień z nazwą stanowiska RUN1 i kolumnami Last QSO „call” i „xyz”
- **WHEN** program startuje
- **THEN** Last QSO pokazuje tylko znak, stanowisko to RUN1, a Dziennik ma wpis WARN „Unknown column xyz for Last QSO in the settings file; ignored”

#### Scenario: Pusty wybór w pliku ustawień
- **GIVEN** plik ustawień z pustą listą kolumn okna Log
- **WHEN** program startuje
- **THEN** okno Log pokazuje 14 domyślnych kolumn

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
