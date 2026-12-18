# Spec Delta

## ADDED Requirements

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
