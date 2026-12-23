# Spec Delta

## MODIFIED Requirements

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

### Requirement: Łączności dyplomu w trybie Contest
W trybie Contest okno SHALL pokazywać QSO niezależnie od profilu zawodów, z odblokowanym filtrem Profilu QSO i z wybranymi kolumnami, bez dodawania kolumn wymiany.

#### Scenario: Wybór podmiotu w zawodach
- **GIVEN** tryb Contest z profilem „CQWW CW 2026” i QSO z 1A tylko w profilu „Dom”
- **WHEN** operator wybiera 1A w DXCC
- **THEN** okno pokazuje QSO z profilu „Dom”, a filtr okna Log się nie zmienia
