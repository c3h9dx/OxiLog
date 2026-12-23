# Spec Delta

## Purpose

Określa wymianę obecności stanowisk zespołu w sieci lokalnej: jak kopie programu znajdują się przez mDNS, co wysyłają do siebie po UDP, jak kopia odbiera i wygasza stanowiska innych operatorów oraz jak to się konfiguruje.

## ADDED Requirements

### Requirement: Wykrywanie stanowisk
Gdy obecność jest włączona i log jest otwarty, program SHALL ogłaszać swoje stanowisko w sieci lokalnej przez mDNS i szukać w ten sposób innych stanowisk swojego zespołu. Ogłoszenie MUST zawierać tylko identyfikator kopii, nazwę stanowiska, zespół, adres i port; operator, częstotliwość i emisja MUST NOT być ogłaszane przez mDNS. Gdy obecność jest wyłączona, program MUST NOT ogłaszać stanowiska ani szukać innych.

#### Scenario: Dwa stanowiska w jednej sieci
- **GIVEN** dwa komputery w tej samej sieci lokalnej, z tym samym zespołem i pustymi listami adresów
- **WHEN** na obu włączona jest obecność
- **THEN** każde stanowisko widzi drugie bez wpisywania adresu

#### Scenario: Przestrojenie radia
- **GIVEN** dwa stanowiska, które się widzą
- **WHEN** operator jednego przestraja radio
- **THEN** drugie dostaje nową częstotliwość w pakiecie obecności, a ogłoszenie mDNS się nie zmienia

### Requirement: Niedostępne wykrywanie
Gdy mDNS nie może działać, program SHALL nadal wymieniać obecność ze stanowiskami z listy adresów, a karta Stanowisko MUST informować, że wykrywanie nie działa. Dziennik MUST dostać wtedy jeden wpis WARN po angielsku z przyczyną.

#### Scenario: Błąd mDNS
- **GIVEN** stanowisko RUN2 na liście adresów
- **WHEN** mDNS nie może się uruchomić
- **THEN** RUN2 jest nadal widoczne, a Dziennik ma wpis WARN `Presence: discovery unavailable:` z przyczyną

### Requirement: Kilka kopii na jednym komputerze
Każde uruchomienie programu SHALL mieć własny, losowy identyfikator kopii. Gdy ustawiony port jest zajęty, program MUST użyć innego wolnego portu i podać go w ogłoszeniu mDNS.

#### Scenario: Dwie kopie ze wspólnymi ustawieniami
- **GIVEN** dwie kopie programu uruchomione na tym samym koncie, z tym samym portem i nazwą stanowiska
- **WHEN** obie mają włączoną obecność i otwarty log tego samego zespołu
- **THEN** każda widzi drugą jako osobne stanowisko

### Requirement: Wysyłanie obecności
Gdy obecność jest włączona i log jest otwarty, program SHALL wysyłać pakiet obecności przez UDP bezpośrednio do każdego wykrytego stanowiska zespołu, pod adresy z listy i do stanowisk zespołu, od których sam dostaje pakiety: od razu po zmianie częstotliwości, emisji, operatora albo nazwy stanowiska oraz co 5 s bez zmian. Program MUST NOT używać adresu rozgłoszeniowego. Gdy obecność jest wyłączona, program MUST NOT wysyłać pakietów.

#### Scenario: Zmiana częstotliwości
- **GIVEN** włączona obecność, stanowisko RUN1, radio na 14 025 kHz
- **WHEN** operator przestraja radio na 14 030 kHz
- **THEN** program od razu wysyła pakiet z częstotliwością 14 030 kHz

#### Scenario: Bez zmian
- **GIVEN** włączona obecność i stała częstotliwość
- **WHEN** mija 12 s
- **THEN** program wysłał co najmniej 2 pakiety obecności

### Requirement: Treść pakietu obecności
Pakiet obecności SHALL być obiektem JSON w UTF-8 z polami: wersja formatu, rodzaj „presence”, identyfikator kopii programu, identyfikator zespołu, nazwa stanowiska, operator, częstotliwość w Hz, emisja, czas wysłania UTC i numer kolejny. Pakiet MUST NOT zawierać innych danych z logu ani Ustawień; brakujące wartości (np. brak operatora) MUST mieć wartość pustą.

#### Scenario: Pakiet bez radia
- **GIVEN** włączona obecność, radio niepołączone, w New QSO częstotliwość 7 012 kHz i emisja CW, operator SP9ABC
- **WHEN** program wysyła pakiet
- **THEN** pakiet zawiera częstotliwość 7 012 000 Hz, emisję CW i operatora SP9ABC

### Requirement: Zespół
Identyfikatorem zespołu SHALL być nazwa zespołu z karty Stanowisko, a gdy jest pusta, identyfikator otwartego logu. Program MUST pomijać pakiety z innym identyfikatorem zespołu, pakiety własnej kopii programu i pakiety, których nie da się odczytać.

#### Scenario: Inny zespół w tej samej sieci
- **GIVEN** dwie kopie z nazwą zespołu „SP9KDA” i trzecia z nazwą „SN0HQ” w tej samej sieci
- **WHEN** wszystkie wysyłają obecność
- **THEN** kopie zespołu SP9KDA widzą tylko siebie nawzajem

#### Scenario: Wspólny plik logu
- **GIVEN** dwie kopie z pustą nazwą zespołu, pracujące na kopiach tego samego pliku logu
- **WHEN** obie wysyłają obecność
- **THEN** każda widzi drugą jako stanowisko zespołu

### Requirement: Wygasanie stanowisk
Program SHALL uznawać stanowisko za nieobecne, gdy przez 15 s nie przyszedł od niego żaden pakiet, i MUST przestać je pokazywać. Pakiet z numerem kolejnym nie większym niż ostatnio odebrany od tej samej kopii (w tym samym uruchomieniu) MUST być pominięty.

#### Scenario: Zamknięcie programu na innym stanowisku
- **GIVEN** widoczne stanowisko RUN2
- **WHEN** operator RUN2 zamyka program
- **THEN** najpóźniej po 15 s stanowisko RUN2 przestaje być widoczne

### Requirement: Lista adresów
Karta Stanowisko SHALL pozwalać wpisać listę adresów IP (z opcjonalnym portem), pod które program wysyła pakiety obecności oprócz stanowisk wykrytych przez mDNS. Bez portu MUST być użyty port z Ustawień. Wystarczy, że adres wpisze jedno z dwóch stanowisk. Niepoprawny adres MUST zostać odrzucony ze wskazaniem pola.

#### Scenario: Stanowisko przez VPN
- **GIVEN** stanowisko zdalne pod adresem 10.8.0.5 w sieci VPN
- **WHEN** użytkownik wpisuje 10.8.0.5 na liście adresów
- **THEN** stanowisko zdalne z tego samego zespołu widzi tę kopię, a ta kopia widzi stanowisko zdalne, choć nie wpisano tam żadnego adresu

### Requirement: Ustawienia obecności
Karta Stanowisko SHALL mieć ustawienia: obecność włączona albo wyłączona (domyślnie wyłączona), nazwa zespołu, port UDP (domyślnie 12073) i lista adresów. Ustawienia MUST być przechowywane lokalnie i MUST działać od razu.

#### Scenario: Włączenie obecności
- **GIVEN** wyłączona obecność i druga kopia zespołu w sieci
- **WHEN** użytkownik włącza obecność na karcie Stanowisko
- **THEN** bez ponownego uruchamiania obie kopie zaczynają się widzieć

### Requirement: Uprawnienie sieci lokalnej na macOS
Paczka programu na macOS SHALL zawierać opis użycia sieci lokalnej, tak żeby system zapytał użytkownika o zgodę przy pierwszym włączeniu obecności.

#### Scenario: Pierwsze włączenie na macOS
- **GIVEN** paczka OxiLog.app na macOS 15 lub nowszym, obecność nigdy wcześniej nie włączona
- **WHEN** użytkownik włącza obecność
- **THEN** system pyta o zgodę na dostęp do sieci lokalnej z opisem z paczki programu
