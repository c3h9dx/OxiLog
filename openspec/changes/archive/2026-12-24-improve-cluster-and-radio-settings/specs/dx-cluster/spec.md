# Zmiana specyfikacji

## ADDED Requirements

### Requirement: Lista i pola serwera obok siebie
Karta Cluster SHALL mieć po lewej listę serwerów z nazwą i adresem oraz polecenie dodania serwera, a po prawej pola wybranego serwera i polecenie jego usunięcia. Lista i pola MUST przewijać się niezależnie, a polecenia MUST być widoczne bez przewijania. Wybór serwera na liście MUST NOT łączyć z nim ani go rozłączać.

#### Scenario: Wybór serwera
- **GIVEN** połączenie z pierwszym z dwóch serwerów na liście
- **WHEN** użytkownik klika na liście drugi serwer
- **THEN** po prawej są pola drugiego serwera, lista jest nadal widoczna, a połączenie z pierwszym trwa

#### Scenario: Wiele serwerów
- **GIVEN** lista z 40 serwerami
- **WHEN** użytkownik przewija listę
- **THEN** pola i polecenia pozostają na miejscu

### Requirement: Serwer pokazany na karcie Cluster
Po pierwszym wejściu na kartę Cluster program SHALL pokazać pola pierwszego serwera z listy. Dodany serwer MUST być od razu wybrany, a po usunięciu MUST być wybrany sąsiedni. Gdy lista jest pusta, karta MUST zachęcać do dodania serwera.

#### Scenario: Wejście na kartę
- **WHEN** użytkownik po uruchomieniu programu otwiera kartę Cluster
- **THEN** pierwszy serwer jest wyróżniony na liście, a po prawej są jego pola

#### Scenario: Dodanie serwera na karcie
- **WHEN** użytkownik wybiera dodanie serwera
- **THEN** nowy serwer jest wyróżniony na liście, a po prawej są jego pola

#### Scenario: Usunięcie ostatniego serwera
- **GIVEN** lista z jednym serwerem
- **WHEN** użytkownik go usuwa
- **THEN** lista jest pusta, a karta zachęca do dodania serwera
