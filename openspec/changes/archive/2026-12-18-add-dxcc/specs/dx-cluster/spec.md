# Spec Delta

## ADDED Requirements

### Requirement: Stopnie oznaczeń nowości w spotach
Oznaczenia nowości w oknie Cluster SHALL mieć dwa stopnie: czerwony, gdy w bieżącym logu nie ma żadnego pasującego QSO, i pomarańczowy, gdy pasujące QSO są, ale żadne nie jest potwierdzone (potwierdzenie jak w oknie DXCC). Oznaczenia MUST aktualizować się po zapisie, edycji i usunięciu QSO oraz po imporcie potwierdzeń.

#### Scenario: Oznaczenie po zapisie QSO
- **GIVEN** spot JA1ABC na 20M w CW z czerwonym wierszem
- **WHEN** użytkownik zapisuje QSO z JA1ABC na 20M w CW
- **THEN** cały wiersz spotu jest pomarańczowy, a komórki pasma i emisji nie mają czerwonego oznaczenia

### Requirement: Nowy kraj w spocie
Okno Cluster SHALL wyróżniać cały wiersz spotu według QSO z krajem DXCC stacji. Bez listy krajów DXCC wiersz MUST NOT być wyróżniany.

#### Scenario: Spot nowego kraju
- **GIVEN** log bez QSO z Japonią
- **WHEN** cluster przysyła spot JA1ABC na 14 025 kHz w CW
- **THEN** cały wiersz spotu jest czerwony, a komórki pasma i emisji nie mają osobnego oznaczenia

#### Scenario: Brak listy krajów
- **GIVEN** lista krajów DXCC jest niedostępna
- **WHEN** cluster przysyła spot JA1ABC
- **THEN** wiersz, pasmo i emisja są bez oznaczeń

### Requirement: Nowe pasmo i emisja w spocie
Okno Cluster SHALL wyróżniać komórkę pasma według QSO z krajem stacji na paśmie spotu, a komórkę emisji według QSO z tym krajem na paśmie spotu w grupie emisji spotu (CW, fonia, cyfrowe). Gdy cały wiersz jest czerwony, te komórki MUST NOT mieć osobnego oznaczenia. Spot bez emisji MUST NOT mieć oznaczenia emisji.

#### Scenario: Kraj zrobiony, niepotwierdzony
- **GIVEN** log z niepotwierdzonym QSO z Japonią na 40M w CW i bez innych QSO z Japonią
- **WHEN** cluster przysyła spot JA1ABC na 14 025 kHz w CW
- **THEN** cały wiersz jest pomarańczowy, a komórki pasma 20M i emisji CW są czerwone

#### Scenario: Nowa emisja na paśmie
- **GIVEN** log z potwierdzonym QSO z Japonią na 20M w CW
- **WHEN** cluster przysyła spot JA1ABC na 14 074 kHz z komentarzem FT8
- **THEN** wiersz i komórka pasma nie są wyróżnione, a komórka emisji jest czerwona

### Requirement: Nowy szczyt SOTA w spocie
Okno Cluster SHALL wyróżniać komórkę SOTA według QSO z referencją SOTA spotu na dowolnym paśmie, niezależnie od wyróżnienia wiersza i od dostępności listy krajów. Spot bez referencji SOTA MUST NOT mieć tego oznaczenia.

#### Scenario: Nowy szczyt SOTA
- **GIVEN** log z potwierdzonymi QSO z krajem OK na wszystkich pasmach i bez QSO z referencją OK/KR-001
- **WHEN** cluster przysyła spot OK1ABC/P z referencją OK/KR-001
- **THEN** wiersz nie jest wyróżniony, a komórka SOTA jest czerwona
