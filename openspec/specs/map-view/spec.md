# map-view Specification

## Purpose

Określa okno Mapa: schematyczną mapę świata w projekcji prostokątnej z pozycją własnej stacji i korespondenta, kierunkiem i odległością do korespondenta oraz terminatorem słonecznym.

## Requirements

### Requirement: Okno Mapa
Program SHALL udostępniać okno Mapa, które MUST dać się otworzyć i zamknąć z menu Okno i które MUST działać w trybie jednookienkowym i wielookienkowym tak jak pozostałe okna, z zapamiętaniem położenia i rozmiaru.

#### Scenario: Otwarcie okna Mapa
- **GIVEN** otwarty log
- **WHEN** użytkownik wybiera Mapa z menu Okno
- **THEN** program pokazuje okno Mapa, a po ponownym uruchomieniu okno jest otwarte w tym samym miejscu

### Requirement: Mapa schematyczna w projekcji prostokątnej
Okno Mapa SHALL pokazywać cały świat w projekcji prostokątnej (długość geograficzna od −180° do 180° w poziomie, szerokość od −90° do 90° w pionie, w proporcji 2:1). Mapa MUST zawierać wyłącznie zarys kontynentów i granice państw; MUST NOT pokazywać kafelków, rzeźby terenu ani nazw miejscowości. Po zmianie rozmiaru okna mapa MUST mieścić się w oknie w całości, z zachowaniem proporcji.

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
Okno Mapa SHALL zaznaczać pozycję własnej stacji z aktywnego Profilu QSO: szerokość i długość geograficzną, a gdy profil ich nie ma, środek lokatora stacji. Gdy nie ma aktywnego profilu albo profil nie określa pozycji, okno MUST pokazać informację, że pozycja stacji jest nieznana.

#### Scenario: Pozycja z lokatora profilu
- **GIVEN** aktywny Profil QSO z lokatorem KN09 i bez współrzędnych
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** mapa zaznacza własną stację w środku pola KN09

#### Scenario: Zmiana aktywnego profilu
- **GIVEN** okno Mapa z pozycją z profilu domowego
- **WHEN** użytkownik wybiera profil SOTA z innym lokatorem
- **THEN** znacznik własnej stacji przenosi się na pozycję z profilu SOTA

#### Scenario: Profil bez pozycji
- **GIVEN** aktywny Profil QSO bez lokatora i bez współrzędnych
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** mapa nie pokazuje znacznika własnej stacji, a okno informuje, że pozycja stacji jest nieznana

### Requirement: Pozycja korespondenta
Gdy w oknie New QSO wpisano poprawny lokator korespondenta, okno Mapa SHALL zaznaczać korespondenta w środku tego lokatora. Gdy lokatora nie wpisano albo jest niepoprawny, mapa MUST NOT pokazywać znacznika korespondenta. Mapa MUST nadążać za zmianami pola na bieżąco, bez zapisu QSO.

#### Scenario: Wpisanie lokatora
- **GIVEN** otwarte okna New QSO i Mapa
- **WHEN** użytkownik wpisuje lokator JO62 w New QSO
- **THEN** mapa zaznacza korespondenta w środku pola JO62

#### Scenario: Wyczyszczenie pól po zapisie
- **GIVEN** mapa ze znacznikiem korespondenta
- **WHEN** użytkownik zapisuje QSO i pola łączności zostają wyczyszczone
- **THEN** znacznik korespondenta znika z mapy

### Requirement: Kierunek i odległość do korespondenta
Gdy znane są pozycje własnej stacji i korespondenta, okno Mapa SHALL łączyć je linią oraz pokazywać tekstem azymut (w stopniach, od północy, krótką drogą) i odległość po kole wielkim (w kilometrach). Tekst MUST być dostępny dla czytnika ekranu.

#### Scenario: Azymut i odległość
- **GIVEN** własna stacja w lokatorze JO90 i korespondent w lokatorze JO62
- **WHEN** okno Mapa pokazuje obie pozycje
- **THEN** okno pokazuje azymut około 300° i odległość około 471 km (środki pól: 19° E 50,5° N i 13° E 52,5° N)

### Requirement: Terminator słoneczny
Okno Mapa SHALL zaciemniać część świata, w której jest noc, wyliczoną z bieżącego czasu UTC, i MUST odświeżać ją co najmniej raz na minutę. Obliczenie MUST NOT wymagać dostępu do internetu.

#### Scenario: Noc nad Pacyfikiem w południe UTC
- **GIVEN** czas 12:00 UTC w dniu równonocy
- **WHEN** użytkownik patrzy na okno Mapa
- **THEN** okolice południka 0° są po stronie dziennej, a okolice południka 180° po stronie nocnej
