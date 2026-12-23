# Zmiany specyfikacji

## RENAMED Requirements

- FROM: `### Requirement: Okna dialogowe okna głównego na wierzchu`
- TO: `### Requirement: Okna dialogowe na wierzchu`

## MODIFIED Requirements

### Requirement: Okna dialogowe na wierzchu
W trybie wielookienkowym otwarcie okna dialogowego (np. Operator, wybór zawodów, import, raport) SHALL pokazać je na wierzchu i uaktywnić, także gdy okno główne było zasłonięte albo zminimalizowane. Ponowne wywołanie polecenia, którego okno dialogowe jest już otwarte, MUST zrobić to samo i MUST NOT zmieniać jego treści. Kolejne komunikaty programu MUST NOT ponownie uaktywniać okna dialogowego, gdy użytkownik przeszedł do innego okna.

#### Scenario: Wybór zawodów z innego okna
- **GIVEN** tryb wielookienkowy, aktywne okno Log zasłaniające okno główne i Profil QSO, który nie wskazuje zawodów
- **WHEN** użytkownik naciska Ctrl/Cmd+L
- **THEN** okno dialogowe z wyborem zawodów jest na wierzchu i aktywne

#### Scenario: Zminimalizowane okno główne
- **GIVEN** tryb wielookienkowy, zminimalizowane okno główne i aktywne okno Mapa
- **WHEN** użytkownik wybiera z menu eksport ADIF
- **THEN** okno dialogowe eksportu ADIF jest widoczne, na wierzchu i aktywne

#### Scenario: Import ADIF po wyborze pliku
- **GIVEN** tryb wielookienkowy i aktywne okno Log
- **WHEN** użytkownik wybiera import ADIF i wskazuje plik w systemowym oknie wyboru
- **THEN** okno dialogowe importu ADIF jest na wierzchu i aktywne

#### Scenario: Ponowne wywołanie
- **GIVEN** otwarty wybór zawodów z zaznaczonymi zawodami, a użytkownik przeszedł do okna Log
- **WHEN** użytkownik naciska Ctrl/Cmd+L
- **THEN** okno dialogowe jest znów aktywne, a zaznaczone zawody się nie zmieniają

#### Scenario: Przejście do innego okna
- **GIVEN** otwarte informacje o logu, a użytkownik przeszedł do okna Mapa
- **WHEN** program odbiera nowe spoty i odczyty z radia
- **THEN** okno Mapa pozostaje aktywne

### Requirement: Raport przy aktywnym innym programie
Raport z importu, pobrania, wysyłki albo przeliczenia, który pojawia się w trybie wielookienkowym, gdy aktywny jest inny program, MUST NOT odbierać mu klawiatury. Okno dialogowe z raportem SHALL pokazać się na wierzchu, gdy użytkownik wróci do dowolnego okna OxiLoga, chyba że żadne okno dialogowe nie jest już otwarte.

#### Scenario: Raport w czasie pracy w programie
- **GIVEN** tryb wielookienkowy, trwające pobieranie potwierdzeń i aktywne okno Log
- **WHEN** pobieranie się kończy
- **THEN** okno dialogowe z raportem jest na wierzchu i aktywne

#### Scenario: Raport w czasie pracy w przeglądarce
- **GIVEN** tryb wielookienkowy, trwające pobieranie potwierdzeń i aktywna przeglądarka
- **WHEN** pobieranie się kończy, a użytkownik po chwili klika w okno Mapa
- **THEN** przeglądarka pozostaje aktywna do kliknięcia, a po nim na wierzchu pokazuje się okno dialogowe z raportem

## ADDED Requirements

### Requirement: Osobne okno na okna dialogowe
W trybie wielookienkowym okna dialogowe okna głównego SHALL pokazywać się w osobnym oknie systemowym, a nie wewnątrz New QSO. Jego pasek tytułu MUST zawierać tytuł okna dialogowego. Przełączenie trybu okien MUST zachować otwarte okno dialogowe i jego treść. W trybie jednookienkowym okna dialogowe MUST pozostać w oknie głównym.

#### Scenario: Import ADIF przy małym New QSO
- **GIVEN** tryb wielookienkowy i New QSO o rozmiarze 880 × 230 px
- **WHEN** użytkownik wybiera plik do importu ADIF
- **THEN** import ADIF jest osobnym oknem systemowym, w którym widać całą treść i przycisk „Importuj”, a New QSO ma nadal 880 × 230 px

#### Scenario: Przełączenie trybu przy otwartym oknie dialogowym
- **GIVEN** tryb wielookienkowy i okno eksportu ADIF z wybranym zakresem „widoczne”
- **WHEN** użytkownik przełącza program w tryb jednookienkowy
- **THEN** eksport ADIF jest nad ramkami okna głównego z nadal wybranym zakresem „widoczne”, a osobnego okna już nie ma

### Requirement: Blokada New QSO przy oknie dialogowym
Dopóki w trybie wielookienkowym otwarte jest okno dialogowe, New QSO SHALL być przyciemnione i MUST NOT przyjmować myszy ani klawiatury. Kliknięcie w New QSO MUST przenieść okno dialogowe na wierzch i uaktywnić je. Pozostałe okna programu MUST działać jak bez okna dialogowego, poza skrótami zawodów.

#### Scenario: Pisanie w zablokowanym New QSO
- **GIVEN** otwarte informacje o logu, kursor w polu znaku New QSO i wpisany znak DL1ABC
- **WHEN** użytkownik uaktywnia New QSO i naciska litery, Enter oraz Esc
- **THEN** pole nadal zawiera DL1ABC, a program nie zapisuje QSO

#### Scenario: Zasłonięte okno dialogowe
- **GIVEN** okno dialogowe zasłonięte przez okno Log
- **WHEN** użytkownik klika w New QSO
- **THEN** okno dialogowe jest na wierzchu i aktywne

### Requirement: Rozmiar i położenie okna dialogowego
Osobne okno dialogowe SHALL mieć rozmiar dopasowany do treści, także gdy treść się zmieni. Treść wyższa niż ekran MUST dać się przewijać. Okno MUST otwierać się nad New QSO na tym samym ekranie, a zmiana treści MUST NOT przenosić go w inne miejsce, chyba że nie mieści się na ekranie. Położenia i rozmiaru program MUST NOT zapamiętywać.

#### Scenario: Postęp i podsumowanie importu
- **GIVEN** okno importu ADIF przesunięte przez użytkownika
- **WHEN** import przechodzi od wyboru profilu przez postęp do podsumowania
- **THEN** okno zmienia wysokość tak, że widać wszystkie przyciski, i zostaje w miejscu wybranym przez użytkownika

#### Scenario: New QSO na drugim monitorze
- **GIVEN** okno New QSO na drugim monitorze
- **WHEN** użytkownik otwiera informacje o logu
- **THEN** okno dialogowe otwiera się na drugim monitorze

### Requirement: Przyciski paska tytułu okna dialogowego
Przycisk zamknięcia osobnego okna dialogowego SHALL działać jak zamknięcie w jego treści. Gdy okna dialogowego nie można zamknąć, MUST NOT nic robić. Okna MUST NOT dać się zminimalizować. Rozmiar MUST dać się zmieniać tylko w oknie „Problematyczne wpisy”.

#### Scenario: Zamknięcie w trakcie importu
- **GIVEN** trwający import ADIF
- **WHEN** użytkownik naciska przycisk zamknięcia okna
- **THEN** okno pozostaje otwarte, a import trwa

#### Scenario: Zamknięcie wyboru zawodów
- **GIVEN** otwarty wybór zawodów
- **WHEN** użytkownik naciska przycisk zamknięcia okna
- **THEN** wybór jest anulowany jak przyciskiem „Anuluj”, a program działa dalej

#### Scenario: Powiększenie problematycznych wpisów
- **GIVEN** okno „Problematyczne wpisy”
- **WHEN** użytkownik powiększa okno
- **THEN** pole z wpisami rośnie razem z oknem

### Requirement: Kilka okien dialogowych naraz
W trybie wielookienkowym program SHALL pokazywać okna dialogowe w jednym oknie systemowym. Gdy otwartych jest kilka, MUST pokazać najwyższe, a po jego zamknięciu poprzednie z zachowaną treścią. Okno Operator MUST być przed wszystkimi innymi.

#### Scenario: Problematyczne wpisy z podsumowania
- **GIVEN** podsumowanie importu z problematycznymi wpisami
- **WHEN** użytkownik otwiera problematyczne wpisy i zamyka je klawiszem Esc
- **THEN** to samo okno pokazuje najpierw wpisy, a potem znów podsumowanie

### Requirement: Powrót do New QSO po oknie dialogowym
Gdy w trybie wielookienkowym użytkownik zamknie ostatnie otwarte okno dialogowe, które było aktywne, program SHALL uaktywnić New QSO. Zamknięcie okna dialogowego, które nie było aktywne, MUST NOT zmieniać aktywnego okna.

#### Scenario: Wybór operatora i następna łączność
- **GIVEN** tryb wielookienkowy i aktywne okno Operator
- **WHEN** użytkownik zatwierdza operatora i wpisuje DL1ABC
- **THEN** znak DL1ABC jest w polu znaku New QSO

### Requirement: Przewijanie okna dialogowego w oknie głównym
W trybie jednookienkowym okno dialogowe wyższe niż okno główne SHALL dać się przewijać tak, że każdy jego przycisk jest osiągalny.

#### Scenario: Niskie okno główne
- **GIVEN** tryb jednookienkowy i okno główne o wysokości 200 px
- **WHEN** użytkownik otwiera import ADIF i przewija okno dialogowe w dół
- **THEN** widać przycisk „Importuj” i można go nacisnąć
