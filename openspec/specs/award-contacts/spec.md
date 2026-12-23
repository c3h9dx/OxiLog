# award-contacts Specification

## Purpose

Okno Łączności dyplomu pokazuje QSO, które liczą się do podmiotu wybranego w oknie Dyplomy, z tabelą i filtrami jak w oknie Log.

## Requirements

### Requirement: Okno Łączności dyplomu
Program SHALL mieć okno „Łączności dyplomu”, zawsze osobne okno systemowe, także w trybie jednookienkowym. Otwierać je MUST tylko wybór podmiotu w oknie Dyplomy. Okno MUST być jedno: kolejny wybór zmienia jego zawartość i przenosi je na wierzch.

#### Scenario: Okno w trybie jednookienkowym
- **GIVEN** tryb jednookienkowy i zrobiony podmiot 1A w DXCC
- **WHEN** operator wybiera 1A w oknie Dyplomy
- **THEN** Łączności dyplomu otwierają się jako osobne okno systemowe, a układ ramek się nie zmienia

#### Scenario: Kolejny podmiot
- **GIVEN** okno Łączności dyplomu z podmiotem 1A, zasłonięte innym oknem
- **WHEN** operator wybiera w DXCC podmiot 3A
- **THEN** to samo okno jest na wierzchu i pokazuje łączności z 3A

### Requirement: Łączności podmiotu
Po wyborze podmiotu okno SHALL pokazywać dokładnie te QSO, które okno Dyplomy liczy do tego podmiotu według reguł dyplomu i wybranego własnego znaku, ze wszystkich emisji, a po wyborze pasma tylko QSO na tym paśmie. Grupa emisji i potwierdzenia wybrane lub pokazane w oknie Dyplomy MUST NOT zawężać listy. Pasmo QSO zapisanego bez pasma MUST wynikać z częstotliwości.

#### Scenario: Wszystkie łączności z krajem
- **GIVEN** log z QSO z krajem 1A na 20M w CW, na 20M w FT8 i na 40M w SSB oraz z QSO z innymi krajami
- **WHEN** operator wybiera 1A w DXCC przy grupie emisji CW
- **THEN** okno pokazuje te trzy QSO i żadnych innych

#### Scenario: Kraj na paśmie
- **GIVEN** log z poprzedniego scenariusza
- **WHEN** operator wybiera 1A na 20M
- **THEN** okno pokazuje dwa QSO na 20M

#### Scenario: Dystrykt Kolumbii w WAS
- **GIVEN** QSO z USA ze stanem „dc” i QSO z Kanady ze stanem „MD”
- **WHEN** operator wybiera MD w WAS
- **THEN** okno pokazuje QSO ze stanem „dc” i nie pokazuje QSO z Kanady

#### Scenario: Kilka parków w jednym QSO
- **GIVEN** QSO z referencją POTA „SP-0001,SP-0002”
- **WHEN** operator wybiera SP-0002 w POTA
- **THEN** okno pokazuje to QSO

#### Scenario: QSO bez zapisanego pasma
- **GIVEN** QSO z 1A na 14025 kHz bez zapisanego pasma
- **WHEN** operator wybiera 1A na 20M
- **THEN** okno pokazuje to QSO

#### Scenario: Wybrany własny znak
- **GIVEN** QSO z 1A pod SP8ABC i pod SP8XYZ oraz wybrany w oknie Dyplomy znak SP8ABC
- **WHEN** operator wybiera 1A w DXCC
- **THEN** okno pokazuje tylko QSO pod SP8ABC

### Requirement: Łączności z lokatorem VUCC
Po wyborze lokatora w kategorii pasma okno SHALL pokazywać QSO liczone w VUCC do tego lokatora, z filtrem pasma tej kategorii. Po wyborze w kategorii Satellite MUST pokazywać łączności satelitarne z tym lokatorem, bez filtra pasma. QSO z lokatorami granicznymi MUST być widoczne przy każdym z nich.

#### Scenario: Lokator na 2M
- **GIVEN** log z QSO z JO90 na 2M, na 70CM i przez satelitę na 2M
- **WHEN** operator wybiera JO90 w kategorii 144 MHz
- **THEN** okno pokazuje tylko QSO na 2M, które nie było satelitarne

#### Scenario: Lokator przez satelitę
- **GIVEN** log z poprzedniego scenariusza
- **WHEN** operator wybiera JO90 w kategorii Satellite
- **THEN** okno pokazuje tylko QSO satelitarne

#### Scenario: Lokator graniczny
- **GIVEN** QSO na 2M z lokatorami granicznymi JO90,JO91
- **WHEN** operator wybiera JO91 w kategorii 144 MHz
- **THEN** okno pokazuje to QSO

### Requirement: Filtry okna Łączności dyplomu
Okno SHALL mieć wyszukiwanie, filtry, polecenie czyszczenia i liczbę QSO takie jak okno Log, filtr podmiotu z nazwą dyplomu i podmiotu oraz filtr własnego znaku z pozycją „wszystkie”. Filtr podmiotu MUST dać się usunąć, ale nie zmienić w tym oknie. Filtry MUST być niezależne od okna Log. Każdy wybór podmiotu w oknie Dyplomy MUST ustawiać podmiot, pasmo i własny znak wybrany w Dyplomach, a pozostałe filtry czyścić. Późniejsza zmiana znaku w oknie Dyplomy MUST NOT zmieniać już pokazanej listy.

#### Scenario: Zawężenie listy
- **GIVEN** okno z łącznościami z 1A na 20M
- **WHEN** operator ustawia filtr emisji CW
- **THEN** okno pokazuje tylko łączności CW z 1A na 20M, a okno Log się nie zmienia

#### Scenario: Zmiana pasma
- **GIVEN** okno z łącznościami z 1A na 20M
- **WHEN** operator ustawia w tym oknie filtr pasma „wszystkie”
- **THEN** okno pokazuje łączności z 1A na wszystkich pasmach

#### Scenario: Nowy wybór czyści filtry
- **GIVEN** okno z łącznościami z 1A i filtrem emisji CW
- **WHEN** operator wybiera w DXCC podmiot 3A
- **THEN** filtr emisji jest pusty, a okno pokazuje wszystkie łączności z 3A

#### Scenario: Czyszczenie filtrów
- **GIVEN** okno z łącznościami z 1A na 20M
- **WHEN** operator wybiera polecenie czyszczenia filtrów
- **THEN** podmiot, pasmo i własny znak są usunięte, a okno pokazuje wszystkie QSO logu

#### Scenario: Zmiana własnego znaku w filtrze
- **GIVEN** okno z łącznościami z 1A pod SP8ABC
- **WHEN** operator ustawia w tym oknie filtr własnego znaku „wszystkie”
- **THEN** okno pokazuje łączności z 1A pod wszystkimi znakami, a wybór w oknie Dyplomy się nie zmienia

### Requirement: Tabela okna Łączności dyplomu
Tabela okna SHALL działać jak tabela okna Log: wybór kolumn, szerokości, sortowanie i wypełnianie okna. Kolumny i szerokości MUST być zapamiętane osobno dla tego okna, domyślnie z kolumnami domyślnymi okna Log. Błędne wpisy kolumn i szerokości tego okna w pliku ustawień MUST być pominięte jak dla okna Log, z nazwą okna „Award contacts” we wpisie WARN.

#### Scenario: Niezależne kolumny
- **GIVEN** domyślne kolumny w oknach Log i Łączności dyplomu
- **WHEN** operator ukrywa QTH korespondenta w oknie Łączności dyplomu i uruchamia program ponownie
- **THEN** okno Łączności dyplomu nie ma kolumny QTH, a okno Log ją ma

#### Scenario: Nieznana kolumna w pliku ustawień
- **GIVEN** plik ustawień z kolumną „xyz” w oknie Łączności dyplomu
- **WHEN** program startuje
- **THEN** pozostałe kolumny tego okna się nie zmieniają, a Dziennik ma wpis WARN „Unknown column xyz for Award contacts in the settings file; ignored”

### Requirement: Łączności dyplomu w trybie Contest
W trybie Contest okno SHALL pokazywać QSO niezależnie od profilu zawodów, z odblokowanym filtrem Profilu QSO i z wybranymi kolumnami, bez dodawania kolumn wymiany.

#### Scenario: Wybór podmiotu w zawodach
- **GIVEN** tryb Contest z profilem „CQWW CW 2026” i QSO z 1A tylko w profilu „Dom”
- **WHEN** operator wybiera 1A w DXCC
- **THEN** okno pokazuje QSO z profilu „Dom”, a filtr okna Log się nie zmienia

### Requirement: Aktualność łączności dyplomu
Otwarte okno SHALL uwzględniać QSO zapisane, zmienione, usunięte i zaimportowane, bez ręcznego odświeżania i bez zmiany filtrów.

#### Scenario: Zmiana kraju w Edycji QSO
- **GIVEN** okno z dwoma QSO z 1A
- **WHEN** operator zmienia w jednym z nich kraj DXCC i zapisuje
- **THEN** okno pokazuje jedno QSO

### Requirement: Zamykanie okna Łączności dyplomu
Okno SHALL zamykać się przy zamknięciu logu i przy otwarciu innego logu. Po uruchomieniu programu MUST być zamknięte, także gdy było otwarte przy zakończeniu pracy. Położenie i rozmiar okna MUST być zapamiętane. Zamknięcie okna Dyplomy MUST NOT zamykać tego okna.

#### Scenario: Ponowne uruchomienie
- **GIVEN** otwarte okno Łączności dyplomu, przesunięte przez operatora
- **WHEN** operator uruchamia program ponownie i wybiera podmiot w oknie Dyplomy
- **THEN** po starcie okno jest zamknięte, a po wyborze podmiotu otwiera się w poprzednim miejscu

#### Scenario: Inny log
- **GIVEN** otwarte okno z łącznościami z 1A
- **WHEN** operator otwiera inny log
- **THEN** okno Łączności dyplomu jest zamknięte

### Requirement: Wydajność łączności dyplomu
Wybór podmiotu, zmiana filtra i sortowanie SHALL odświeżać listę w czasie krótszym niż 0,5 s w logu ze 100 000 QSO.

#### Scenario: Duży log
- **GIVEN** log ze 100 000 QSO
- **WHEN** operator wybiera podmiot w oknie Dyplomy
- **THEN** lista jego łączności jest widoczna w czasie krótszym niż 0,5 s
