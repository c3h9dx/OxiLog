# Spec Delta

## Purpose

Określa współpracę OxiLog z ARRL Logbook of the World: wybór lokalizacji stacji i certyfikatu z TQSL, podpis i wysyłkę QSO oraz pobieranie raportu potwierdzeń LoTW.

## ADDED Requirements

### Requirement: Konto i lokalizacja stacji LoTW
Karta Serwisy w Ustawieniach SHALL mieć sekcję LoTW z przełącznikiem, loginem, hasłem, wyborem lokalizacji stacji z listy lokalizacji TQSL i opcjonalnym hasłem klucza prywatnego. Znakiem stacji konta MUST być znak certyfikatu wybranej lokalizacji.

#### Scenario: Wybór lokalizacji
- **GIVEN** TQSL z lokalizacjami „Dom” (SP9ABC) i „Działka” (SP9ABC/P)
- **WHEN** użytkownik wybiera w sekcji LoTW lokalizację „Działka”
- **THEN** znakiem stacji konta LoTW jest SP9ABC/P

### Requirement: Brak certyfikatu albo lokalizacji
Gdy tqsllib nie jest dostępna albo nie ma żadnej lokalizacji stacji z ważnym certyfikatem, sekcja LoTW SHALL to wskazać i wyjaśnić, że certyfikat i lokalizację przygotowuje się w TQSL. Polecenie wysyłki do LoTW MUST być wtedy niedostępne, a pobieranie potwierdzeń MAY działać.

#### Scenario: TQSL bez lokalizacji
- **GIVEN** zainstalowany TQSL z certyfikatem, ale bez lokalizacji stacji
- **WHEN** użytkownik otwiera sekcję LoTW
- **THEN** sekcja informuje, że trzeba utworzyć lokalizację stacji w TQSL, a polecenie wysyłki do LoTW jest niedostępne

### Requirement: Podpis i wysyłka do LoTW
Polecenie „Wyślij oczekujące do LoTW” SHALL podpisać oczekujące QSO certyfikatem wybranej lokalizacji i wysłać podpisany plik do LoTW. Gdy LoTW przyjmie plik, podpisane QSO MUST dostać stan „wysłane”. Gdy go odrzuci, żadne QSO nie zmienia stanu, a raport podaje komunikat LoTW.

#### Scenario: Przyjęty plik
- **GIVEN** 12 QSO do wysłania ze znakiem stacji SP9ABC i lokalizacja „Dom” z ważnym certyfikatem SP9ABC
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW, a LoTW przyjmuje plik
- **THEN** 12 QSO ma stan LoTW „wysłane” z dzisiejszą datą

### Requirement: QSO, których nie da się podpisać
Program SHALL odrzucić z przyczyną, bez podpisu, QSO z datą spoza okresu ważności certyfikatu oraz QSO, którego efektywny własny lokator różni się w pierwszych czterech znakach od lokatora lokalizacji stacji. QSO, które tqsllib rozpoznaje jako już wysłane, MUST mieć wynik „już obecne”.

#### Scenario: QSO sprzed certyfikatu
- **GIVEN** certyfikat ważny od 2020-01-01 i QSO do wysłania z 2019-06-01
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW
- **THEN** QSO ma nadal stan „do wysłania”, a raport podaje, że data jest poza okresem ważności certyfikatu

#### Scenario: Inny lokator
- **GIVEN** lokalizacja stacji z lokatorem KN09 i QSO z efektywnym własnym lokatorem JO90
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW
- **THEN** QSO nie jest podpisane, a raport podaje różnicę lokatorów

### Requirement: Hasło klucza prywatnego
Gdy klucz prywatny certyfikatu jest chroniony hasłem, program SHALL użyć hasła z sekcji LoTW. Brak albo błąd hasła MUST przerwać wysyłkę przed podpisaniem, z komunikatem o haśle klucza, bez zmiany stanów QSO.

#### Scenario: Błędne hasło klucza
- **GIVEN** certyfikat z kluczem chronionym hasłem i błędne hasło w sekcji LoTW
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW
- **THEN** program nic nie wysyła i informuje o błędnym haśle klucza prywatnego

### Requirement: Pobieranie raportu LoTW
Polecenie „Pobierz potwierdzenia z LoTW” SHALL pobrać z LoTW raport potwierdzeń dla znaku stacji konta, otrzymanych od dnia ostatniego udanego pobrania (przy pierwszym: wszystkich), ze szczegółami QSL, i zastosować go jako import potwierdzeń LoTW. Odpowiedź, która nie jest raportem ADIF, MUST NOT zmienić żadnego QSO.

#### Scenario: Nowe potwierdzenia
- **GIVEN** niepotwierdzone QSO z J61SY na 160M w FT8 i raport LoTW z potwierdzeniem tego QSO
- **WHEN** użytkownik pobiera potwierdzenia z LoTW
- **THEN** QSO ma potwierdzenie LoTW z datą z raportu

#### Scenario: Błędny login do LoTW
- **GIVEN** konto LoTW z błędnym hasłem
- **WHEN** użytkownik pobiera potwierdzenia, a LoTW zwraca stronę z informacją o błędnym loginie
- **THEN** program pokazuje, że dane logowania zostały odrzucone, a log się nie zmienia

### Requirement: Wpisy LoTW w Dzienniku
OxiLog SHALL dodawać wpisy: INFO z wersją tqsllib i liczbą lokalizacji przy pierwszym użyciu w sesji, INFO z liczbą podpisanych QSO przed wysyłką, WARN dla każdego QSO odrzuconego przed podpisem (znak, czas, przyczyna) i ERROR, gdy tqsllib nie da się załadować albo podpis się nie powiódł. Wpisy MUST NOT zawierać haseł.

#### Scenario: Brak tqsllib
- **WHEN** program nie może załadować tqsllib
- **THEN** Dziennik ma wpis ERROR z przyczyną, a sekcja LoTW wskazuje brak TQSL
