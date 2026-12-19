# map-view Specification

## Purpose

Określa okno Mapa: schematyczną mapę świata w projekcji prostokątnej z pozycją własnej stacji i korespondenta, kierunkiem i odległością do korespondenta oraz terminatorem słonecznym.

## Requirements

### Requirement: Okno Mapa
Program SHALL udostępniać okno Mapa, które MUST dać się otworzyć i zamknąć z menu Okno i które MUST działać w trybie jednookienkowym i wielookienkowym tak jak pozostałe okna, z zapamiętaniem miejsca w układzie ramek albo położenia i rozmiaru okna.

#### Scenario: Otwarcie okna Mapa
- **GIVEN** otwarty log
- **WHEN** użytkownik wybiera Mapa z menu Okno
- **THEN** program pokazuje okno Mapa, a po ponownym uruchomieniu okno jest otwarte w tym samym miejscu

### Requirement: Mapa schematyczna w projekcji prostokątnej
Okno Mapa SHALL pokazywać cały świat w projekcji prostokątnej (długość geograficzna od −180° do 180° w poziomie, szerokość od −90° do 90° w pionie, w proporcji 2:1), z południkiem 0° w środku. Mapa MUST zawierać wyłącznie zarys kontynentów i granice państw; MUST NOT pokazywać kafelków, rzeźby terenu ani nazw miejscowości. Po zmianie rozmiaru okna mapa MUST mieścić się w oknie w całości, z zachowaniem proporcji.

#### Scenario: Zmiana rozmiaru okna
- **GIVEN** otwarte okno Mapa
- **WHEN** użytkownik zmienia rozmiar okna
- **THEN** cała mapa świata pozostaje widoczna, bez zniekształcenia proporcji

### Requirement: Mapa bez dostępu do internetu
Dane mapy SHALL być częścią programu. Okno Mapa MUST działać w pełni bez połączenia z internetem.

#### Scenario: Praca bez sieci
- **GIVEN** komputer bez połączenia z internetem
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** mapa pokazuje kontury kontynentów i granice państw

### Requirement: Pozycja własnej stacji
Okno Mapa SHALL zaznaczać pozycję własnej stacji z aktywnego Profilu QSO: szerokość i długość geograficzną, a gdy profil ich nie ma, środek lokatora stacji. Gdy nie ma aktywnego profilu albo profil nie określa pozycji, mapa MUST NOT pokazywać znacznika własnej stacji ani azymutu i odległości.

#### Scenario: Pozycja z lokatora profilu
- **GIVEN** aktywny Profil QSO z lokatorem KN09 i bez współrzędnych
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** mapa zaznacza własną stację w środku pola KN09

#### Scenario: Zmiana aktywnego profilu
- **GIVEN** okno Mapa z pozycją z profilu domowego
- **WHEN** użytkownik wybiera profil SOTA z innym lokatorem
- **THEN** znacznik własnej stacji przenosi się na pozycję z profilu SOTA

#### Scenario: Profil bez pozycji
- **GIVEN** aktywny Profil QSO bez lokatora i bez współrzędnych, w New QSO wpisany lokator JO62
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** mapa zaznacza tylko korespondenta, bez znacznika własnej stacji i bez azymutu i odległości

### Requirement: Pozycja korespondenta
Gdy w oknie New QSO wpisano poprawny lokator korespondenta, okno Mapa SHALL zaznaczać korespondenta w środku tego lokatora. Bez poprawnego lokatora, gdy znak ma kraj DXCC, mapa MUST zaznaczać korespondenta w środku tego kraju, a azymut (na mapie i w New QSO) MUST mieć znak „≈”. Gdy nie ma ani lokatora, ani kraju, mapa MUST NOT pokazywać znacznika korespondenta. Mapa MUST nadążać za zmianami pól na bieżąco, bez zapisu QSO.

#### Scenario: Wpisanie lokatora
- **GIVEN** otwarte okna New QSO i Mapa
- **WHEN** użytkownik wpisuje lokator JO62 w New QSO
- **THEN** mapa zaznacza korespondenta w środku pola JO62

#### Scenario: Wyczyszczenie pól po zapisie
- **GIVEN** mapa ze znacznikiem korespondenta
- **WHEN** użytkownik zapisuje QSO i pola łączności zostają wyczyszczone
- **THEN** znacznik korespondenta znika z mapy

#### Scenario: Pozycja z kraju DXCC
- **GIVEN** otwarte okna New QSO i Mapa, dostępna lista krajów
- **WHEN** użytkownik wpisuje znak JA1ABC bez lokatora
- **THEN** mapa zaznacza korespondenta w środku Japonii, a napis z azymutem i odległością na mapie oraz azymut w New QSO zaczynają się od „≈”

### Requirement: Kierunek i odległość do korespondenta
Gdy znane są pozycje własnej stacji i korespondenta, okno Mapa SHALL łączyć je linią krótkiej drogi (short path) po kole wielkim i MUST pokazywać na mapie, w rogu, krótki napis z azymutem (w stopniach, od północy, krótką drogą) i odległością po kole wielkim (w kilometrach).

#### Scenario: Azymut i odległość
- **GIVEN** własna stacja w lokatorze JO90, korespondent w lokatorze JO62, mapa 600 × 300 px
- **WHEN** okno Mapa pokazuje obie pozycje
- **THEN** na mapie widać napis z azymutem około 300° i odległością około 471 km (środki pól: 19° E 50,5° N i 13° E 52,5° N)

### Requirement: Terminator słoneczny
Okno Mapa SHALL zaciemniać część świata, w której jest noc, wyliczoną z bieżącego czasu UTC, i MUST odświeżać ją co najmniej raz na minutę. Obliczenie MUST NOT wymagać dostępu do internetu.

#### Scenario: Noc nad Pacyfikiem w południe UTC
- **GIVEN** czas 12:00 UTC w dniu równonocy
- **WHEN** użytkownik patrzy na okno Mapa
- **THEN** okolice południka 0° są po stronie dziennej, a okolice południka 180° po stronie nocnej

### Requirement: Mapa wypełnia okno
Mapa SHALL zajmować cały obszar okna Mapa w jednym wymiarze, wyśrodkowana; w drugim wymiarze pozostają puste pasy po obu stronach. Okno MUST NOT zawierać poza mapą wierszy tekstu; informacje są tylko na mapie.

#### Scenario: Szerokie okno
- **GIVEN** okno Mapa o obszarze 900 × 300 px
- **WHEN** użytkownik patrzy na okno
- **THEN** mapa ma 600 × 300 px, zajmuje całą wysokość, a po lewej i prawej stronie są puste pasy po 150 px

#### Scenario: Wysokie okno
- **GIVEN** okno Mapa o obszarze 400 × 400 px
- **WHEN** użytkownik patrzy na okno
- **THEN** mapa ma 400 × 200 px, zajmuje całą szerokość, a nad nią i pod nią są puste pasy po 100 px

### Requirement: Long path
Gdy znane są pozycje własnej stacji i korespondenta, okno Mapa SHALL rysować także linię długiej drogi (long path) po kole wielkim, w kolorze niebieskim, odróżnialną od linii krótkiej drogi. Do długiej drogi MUST NOT być napisu z azymutem ani odległością.

#### Scenario: Obie drogi
- **GIVEN** własna stacja w lokatorze JO90, korespondent w lokatorze JO62
- **WHEN** okno Mapa pokazuje obie pozycje
- **THEN** mapa pokazuje linię krótkiej drogi i niebieską linię długiej drogi, która okrąża Ziemię w przeciwną stronę, a napis zawiera tylko azymut i odległość krótkiej drogi

### Requirement: Minimalny rozmiar Mapy
Okno Mapa (okno systemowe w trybie wielookienkowym albo ramka w trybie jednookienkowym) MUST NOT dać się zmniejszyć tak, by mapa była mniejsza niż 300 × 150 px. W trybie jednookienkowym przeciąganie podziału ramek MUST NOT zmniejszać ramki Mapy poniżej tego minimum, a okno główne MUST NOT dać się zmniejszyć tak, by ramka Mapy się nie mieściła.

#### Scenario: Zmniejszanie okna systemowego Mapy
- **GIVEN** tryb wielookienkowy z otwartym oknem Mapa
- **WHEN** użytkownik zmniejsza okno Mapa, ile się da
- **THEN** mapa ma co najmniej 300 × 150 px i napis z azymutem jest widoczny

#### Scenario: Przeciąganie podziału ramek
- **GIVEN** tryb jednookienkowy z ramką Mapa obok ramki Log
- **WHEN** użytkownik przeciąga podział w stronę ramki Mapa
- **THEN** ramka Mapa nie zmniejsza się poniżej rozmiaru, przy którym mapa ma 300 × 150 px

#### Scenario: Zmniejszanie okna głównego
- **GIVEN** tryb jednookienkowy z ramką Mapa
- **WHEN** użytkownik zmniejsza okno główne, ile się da
- **THEN** mapa w ramce ma co najmniej 300 × 150 px

### Requirement: Indeks K i SFI
Okno Mapa SHALL pokazywać na mapie, w prawym dolnym rogu (po przeciwnej stronie niż napis z azymutem), krótki napis z ostatnim planetarnym indeksem K (Kp) i strumieniem słonecznym 10,7 cm (SFI), bez czasu pomiaru. Wartości MUST pochodzić z danych pobranych z internetu albo z ich lokalnej kopii. Gdy indeks K jest starszy niż 12 godzin albo SFI (mierzony raz dziennie) starszy niż 48 godzin, napis MUST oznaczać wartości jako nieaktualne.

#### Scenario: Aktualne wartości
- **GIVEN** pobrane dane: Kp 3 o 12:00 UTC i SFI 145 z dzisiejszego pomiaru, mapa 600 × 300 px
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** w prawym dolnym rogu mapy widać „K 3 · SFI 145” bez czasu pomiaru

#### Scenario: Stare dane
- **GIVEN** lokalna kopia z pomiarem sprzed 2 dni i brak sieci
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** napis pokazuje wartości z kopii z oznaczeniem, że są nieaktualne

#### Scenario: Brak danych
- **GIVEN** pierwsze uruchomienie programu bez sieci, brak lokalnej kopii
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** na mapie nie ma napisu z indeksem K i SFI, a mapa działa normalnie

### Requirement: Odświeżanie indeksu K i SFI
Program SHALL odświeżać indeks K i SFI co 3 godziny według zasad pobierania danych w tle. Okno Mapa MUST pokazać nowe wartości od razu po pobraniu, bez ponownego otwierania okna.

#### Scenario: Nowe wartości przy otwartej Mapie
- **GIVEN** otwarte okno Mapa z wartością K 2
- **WHEN** program pobiera nowe dane z wartością K 4
- **THEN** okno Mapa pokazuje K 4 bez działania użytkownika

### Requirement: Odświeżenie mapy po przełączeniu motywu

Przy zmianie aktywnego motywu otwarta Mapa SHALL przy pierwszym odrysowaniu użyć dla podkładu i nakładek tych samych kolorów co po uruchomieniu aplikacji w motywie docelowym. Zachowanie MUST działać w ramce i w osobnym oknie bez restartu, ponownego otwierania Mapy ani zmiany jej rozmiaru.

#### Scenario: Przełączenie z ciemnego motywu na jasny

- **GIVEN** otwarta Mapa w ciemnym motywie
- **WHEN** interfejs przechodzi na jasny motyw
- **THEN** woda, ląd, granice i widoczne nakładki od razu mają kolory mapy uruchomionej w jasnym motywie

#### Scenario: Przełączenie z jasnego motywu na ciemny

- **GIVEN** otwarta Mapa w jasnym motywie
- **WHEN** interfejs przechodzi na ciemny motyw
- **THEN** woda, ląd, granice i widoczne nakładki od razu mają kolory mapy uruchomionej w ciemnym motywie
