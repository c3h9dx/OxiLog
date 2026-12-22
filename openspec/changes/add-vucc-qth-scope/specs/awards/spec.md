# Spec Delta

## ADDED Requirements

### Requirement: Zakres własnych QTH w VUCC
Szczegóły VUCC SHALL pokazywać własne pozycje pogrupowane według profilu i efektywnego własnego lokatora oraz pozwalać wybrać jedną albo kilka z nich. Po wyborze wyniki i liczniki VUCC MUST obejmować tylko QSO z wybranych pozycji.

#### Scenario: Przekroczony limit odległości
- **GIVEN** dwa własne QTH oddalone o 250 km
- **WHEN** operator przegląda wspólny wynik dla tych QTH na 6 m
- **THEN** wspólny wynik jest pokazany i oznaczony jako wstępny
- **AND** operator może przeglądać postęp obu QTH osobno

### Requirement: Poświadczenie zakresu QTH w VUCC
Operator SHALL móc poświadczyć, że wybrane pozycje mieszczą się w limicie: 200 km między każdą parą dla 50–1296 MHz i Satellite oraz okrąg o średnicy 300 m od 2,3 GHz. Wynik kategorii bez poświadczenia jej limitu MUST być oznaczony jako wstępny. Poświadczenie MUST być niedostępne bez wybranej pozycji i przy pozycji bez własnego lokatora. Zmiana wybranych pozycji albo ich lokatorów MUST je unieważnić.

#### Scenario: Poświadczony zakres
- **GIVEN** operator wybrał jedno QTH i poświadczył limit 200 km
- **WHEN** operator przegląda wynik na 2 m
- **THEN** wynik na 2 m obejmuje tylko QSO z tego QTH i nie jest oznaczony jako wstępny

#### Scenario: Zmiana wybranych pozycji
- **GIVEN** operator poświadczył limit dla jednego QTH
- **WHEN** operator dodaje do wyboru drugie QTH
- **THEN** poświadczenie znika, a wynik jest znów oznaczony jako wstępny

#### Scenario: Pozycja bez lokatora
- **GIVEN** operator wybrał pozycję bez własnego lokatora
- **WHEN** operator przegląda poświadczenie zakresu
- **THEN** poświadczenie jest niedostępne, a wynik jest oznaczony jako wstępny
