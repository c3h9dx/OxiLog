# Spec Delta

## MODIFIED Requirements

### Requirement: Mapa schematyczna w projekcji prostokątnej
Okno Mapa SHALL pokazywać cały świat w projekcji prostokątnej (długość geograficzna od −180° do 180° w poziomie, szerokość od −90° do 90° w pionie, w proporcji 2:1), z południkiem 0° w środku. Mapa MUST zawierać wyłącznie zarys kontynentów i granice państw; MUST NOT pokazywać kafelków, rzeźby terenu ani nazw miejscowości. Po zmianie rozmiaru okna mapa MUST mieścić się w oknie w całości, z zachowaniem proporcji.

#### Scenario: Zmiana rozmiaru okna
- **GIVEN** otwarte okno Mapa
- **WHEN** użytkownik zmienia rozmiar okna
- **THEN** cała mapa świata pozostaje widoczna, bez zniekształcenia proporcji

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

### Requirement: Kierunek i odległość do korespondenta
Gdy znane są pozycje własnej stacji i korespondenta, okno Mapa SHALL łączyć je linią krótkiej drogi (short path) po kole wielkim i MUST pokazywać na mapie, w rogu, krótki napis z azymutem (w stopniach, od północy, krótką drogą) i odległością po kole wielkim (w kilometrach).

#### Scenario: Azymut i odległość
- **GIVEN** własna stacja w lokatorze JO90, korespondent w lokatorze JO62, mapa 600 × 300 px
- **WHEN** okno Mapa pokazuje obie pozycje
- **THEN** na mapie widać napis z azymutem około 300° i odległością około 471 km (środki pól: 19° E 50,5° N i 13° E 52,5° N)

## ADDED Requirements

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
