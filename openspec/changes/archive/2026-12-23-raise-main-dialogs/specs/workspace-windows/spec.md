# Spec Delta

## ADDED Requirements

### Requirement: Okna dialogowe okna głównego na wierzchu
W trybie wielookienkowym otwarcie okna dialogowego pokazywanego w oknie głównym (Operator, wybór zawodów, informacje o logu, import, eksport, raport) SHALL przenieść okno główne na wierzch i uaktywnić je, także gdy było zasłonięte albo zminimalizowane. Ponowne wywołanie polecenia, którego okno dialogowe jest już otwarte, MUST zrobić to samo i MUST NOT zmieniać jego treści. Kolejne komunikaty programu MUST NOT ponownie uaktywniać okna głównego, gdy użytkownik przeszedł do innego okna.

#### Scenario: Wybór zawodów z innego okna
- **GIVEN** tryb wielookienkowy, aktywne okno Log zasłaniające okno główne i Profil QSO, który nie wskazuje zawodów
- **WHEN** użytkownik naciska Ctrl/Cmd+L
- **THEN** okno główne z wyborem zawodów jest na wierzchu i aktywne

#### Scenario: Zminimalizowane okno główne
- **GIVEN** tryb wielookienkowy, zminimalizowane okno główne i aktywne okno Mapa
- **WHEN** użytkownik wybiera z menu eksport ADIF
- **THEN** okno główne wraca na ekran, jest aktywne i pokazuje okno eksportu ADIF

#### Scenario: Import ADIF po wyborze pliku
- **GIVEN** tryb wielookienkowy i aktywne okno Log
- **WHEN** użytkownik wybiera import ADIF i wskazuje plik w systemowym oknie wyboru
- **THEN** okno główne z oknem importu ADIF jest na wierzchu i aktywne

#### Scenario: Ponowne wywołanie
- **GIVEN** otwarty wybór zawodów z zaznaczonymi zawodami, a użytkownik przeszedł do okna Log
- **WHEN** użytkownik naciska Ctrl/Cmd+L
- **THEN** okno główne jest znów aktywne, a zaznaczone zawody się nie zmieniają

#### Scenario: Przejście do innego okna
- **GIVEN** otwarte informacje o logu, a użytkownik przeszedł do okna Mapa
- **WHEN** program odbiera nowe spoty i odczyty z radia
- **THEN** okno Mapa pozostaje aktywne

### Requirement: Raport przy aktywnym innym programie
Raport z importu, pobrania, wysyłki albo przeliczenia, który pojawia się w trybie wielookienkowym, gdy aktywny jest inny program, MUST NOT odbierać mu klawiatury. Okno główne z raportem SHALL wyjść na wierzch, gdy użytkownik wróci do dowolnego okna OxiLoga, chyba że żadne okno dialogowe okna głównego nie jest już otwarte.

#### Scenario: Raport w czasie pracy w programie
- **GIVEN** tryb wielookienkowy, trwające pobieranie potwierdzeń i aktywne okno Log
- **WHEN** pobieranie się kończy
- **THEN** okno główne z raportem jest na wierzchu i aktywne

#### Scenario: Raport w czasie pracy w przeglądarce
- **GIVEN** tryb wielookienkowy, trwające pobieranie potwierdzeń i aktywna przeglądarka
- **WHEN** pobieranie się kończy, a użytkownik po chwili klika w okno Mapa
- **THEN** przeglądarka pozostaje aktywna do kliknięcia, a po nim na wierzch wychodzi okno główne z raportem
