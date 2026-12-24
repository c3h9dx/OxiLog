# Zmiany specyfikacji

## ADDED Requirements

### Requirement: Własna karta w nowych QSO ze slave
Nowe QSO ze slave SHALL być zapisane na masterze ze stanem własnej karty, datą wysłania, drogą i managerem ze slave.

#### Scenario: Karta w kolejce na slave
- **GIVEN** nowe QSO na slave z kartą „w kolejce do druku”, drogą „biuro” i managerem SP9ZZ
- **WHEN** użytkownik je importuje
- **THEN** QSO na masterze ma ten sam stan, drogę i managera

## MODIFIED Requirements

### Requirement: Dane pomijane w porównaniu QSO
Porównanie QSO SHALL pomijać stany wysłania i potwierdzenia (LoTW, eQSL, Club Log, karta QSL), drogę wysłania własnej karty i managera QSL oraz DXCC, kontynent i strefy korespondenta. Różnica w każdym innym polu MUST dawać niezgodność, także gdy pole jest wypełnione tylko po jednej stronie.

#### Scenario: QSO wysłane i potwierdzone na masterze
- **GIVEN** zaimportowane QSO, które z mastera wysłano do LoTW i którego potwierdzenie nie zmieniło innych pól niż DXCC i strefy
- **WHEN** użytkownik importuje ponownie
- **THEN** QSO jest ponownie zaimportowane, nie niezgodne

#### Scenario: Lokator uzupełniony na masterze
- **GIVEN** zaimportowane QSO bez lokatora, któremu potwierdzenie LoTW na masterze dodało lokator JO90
- **WHEN** użytkownik importuje ponownie
- **THEN** QSO jest niezgodne, a na masterze ma nadal lokator JO90

#### Scenario: Karta obsłużona na masterze
- **GIVEN** zaimportowane QSO, któremu na masterze ustawiono managera SP9ZZ i własną kartę „wysłana” przez biuro
- **WHEN** użytkownik importuje ponownie
- **THEN** QSO jest ponownie zaimportowane, nie niezgodne, a na masterze karta jest nadal „wysłana”
