# lotw Specification

## Purpose

Określa współpracę OxiLog z ARRL Logbook of the World: wybór lokalizacji stacji i certyfikatu z TQSL, podpis i wysyłkę QSO oraz pobieranie raportu potwierdzeń LoTW.

## Requirements

### Requirement: Propagacja i dane odbioru w wysyłce do LoTW
Rekord QSO przekazywany do podpisu SHALL zawierać propagację, nazwę satelity oraz pasmo i częstotliwość odbioru, gdy QSO je ma.

#### Scenario: Wysłanie łączności satelitarnej
- **GIVEN** QSO do wysłania z propagacją SAT, satelitą RS-44, pasmem 2M i pasmem odbioru 70CM
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW
- **THEN** rekord przekazany do podpisu ma `PROP_MODE` SAT, `SAT_NAME` RS-44 i `BAND_RX` 70cm

### Requirement: Niepełne dane satelity przy wysyłce do LoTW
Program SHALL odrzucić bez podpisu QSO z propagacją SAT bez nazwy satelity i QSO z nazwą satelity bez propagacji SAT. QSO satelitarne, którego dane odrzuca TQSL, np. z nieznaną nazwą satelity, SHALL być odrzucone z przyczyną od TQSL. Odrzucone QSO MUST zostać do wysłania, z przyczyną w raporcie, i MUST NOT zatrzymywać wysyłki pozostałych QSO.

#### Scenario: Brak nazwy satelity
- **GIVEN** 3 QSO do wysłania dobrane do lokalizacji „Dom”, z których jedno ma propagację SAT bez nazwy satelity
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW, a LoTW przyjmuje plik
- **THEN** 2 QSO mają stan „wysłane”, a trzecie nadal „do wysłania”, z informacją w raporcie o braku nazwy satelity

#### Scenario: Satelita nieznany TQSL
- **GIVEN** 3 QSO do wysłania dobrane do lokalizacji „Dom”, z których jedno ma propagację SAT i satelitę „XYZ”, którego TQSL nie zna
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW, a LoTW przyjmuje plik
- **THEN** 2 QSO mają stan „wysłane”, a trzecie nadal „do wysłania”, z przyczyną od TQSL w raporcie

### Requirement: Konto LoTW i lokalizacje stacji
Karta Serwisy w Ustawieniach SHALL mieć sekcję LoTW z przełącznikiem, loginem, hasłem i opcjonalnym hasłem klucza prywatnego (jednym dla wszystkich kluczy) oraz listą lokalizacji stacji z TQSL, tylko do odczytu. Lista MUST podawać dla każdej lokalizacji nazwę, znak, lokator, DXCC, strefy CQ i ITU, IOTA oraz to, czy lokalizacja ma ważny certyfikat z kluczem. Sekcja MUST NOT mieć wyboru lokalizacji: lokalizację dobiera program dla każdego QSO.

#### Scenario: Lista lokalizacji
- **GIVEN** TQSL z lokalizacjami „Dom” (SP9ABC, KN09ab, DXCC 269, CQ 15, ITU 28) i „Działka” (SP9ABC/P, KO00cd) z ważnymi certyfikatami
- **WHEN** użytkownik otwiera sekcję LoTW
- **THEN** sekcja pokazuje obie lokalizacje z ich danymi i oznaczeniem ważnego certyfikatu, bez pola wyboru lokalizacji

### Requirement: Dobór lokalizacji stacji do QSO
Przy wysyłce program SHALL dobrać dla każdego QSO lokalizację stacji TQSL zgodną z efektywnymi danymi stacji QSO. Znak stacji QSO MUST być równy znakowi lokalizacji. Gdy lokalizacja ma ustawiony lokator, DXCC, strefę CQ lub ITU, IOTA albo stan lub powiat (w podmiotach DXCC, w których sprawdza je TQSL), QSO MUST mieć to pole z tą samą wartością; puste pole w QSO jest wtedy niezgodne. Pole puste w lokalizacji jest zgodne z każdą wartością z QSO, a do LoTW trafia wartość z QSO.

#### Scenario: Dwie lokalizacje
- **GIVEN** lokalizacje „Dom” (SP9ABC, KN09ab) i „Działka” (SP9ABC/P, KO00cd) z ważnymi certyfikatami oraz oczekujące QSO stacji SP9ABC z lokatorem KN09ab i stacji SP9ABC/P z lokatorem KO00cd
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW
- **THEN** QSO stacji SP9ABC są podpisane lokalizacją „Dom”, a QSO stacji SP9ABC/P lokalizacją „Działka”

#### Scenario: Pole lokalizacji puste w QSO
- **GIVEN** jedyna lokalizacja znaku SP9ABC to „Wyspa” (JO94, IOTA EU-024), a QSO stacji SP9ABC ma lokator JO94 bez IOTA
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW
- **THEN** QSO nie jest podpisane, a raport podaje brakującą kombinację (SP9ABC, JO94, bez IOTA)

#### Scenario: Pole puste w lokalizacji
- **GIVEN** lokalizacja „Dom” (SP9ABC, KN09ab) bez IOTA i stref oraz QSO stacji SP9ABC z lokatorem KN09ab, strefą CQ 15 i strefą ITU 28
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW
- **THEN** QSO jest podpisane lokalizacją „Dom”, a do LoTW trafiają strefy z QSO

### Requirement: Lokator przy doborze lokalizacji
Lokalizacja z lokatorem 6-znakowym SHALL pasować do QSO z lokatorem 4-znakowym, gdy zgadzają się pierwsze cztery znaki. Lokalizacja z lokatorem 4-znakowym MUST NOT pasować do QSO z lokatorem 6-znakowym.

#### Scenario: Lokator 4-znakowy w QSO
- **GIVEN** lokalizacja „Dom” z lokatorem KN09ab i QSO z FT8 z własnym lokatorem KN09
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW
- **THEN** QSO jest podpisane lokalizacją „Dom”

#### Scenario: Lokator 6-znakowy w QSO przy 4-znakowym w lokalizacji
- **GIVEN** jedyna lokalizacja znaku SP9ABC ma lokator KN09, a QSO ma własny lokator KN09ab
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW
- **THEN** QSO nie jest podpisane, a raport podaje brakującą kombinację z lokatorem KN09ab

### Requirement: Brak albo kilka pasujących lokalizacji
Gdy do QSO pasuje kilka lokalizacji stacji, program SHALL odrzucić QSO z przyczyną wymieniającą nazwy pasujących lokalizacji. Gdy nie pasuje żadna, QSO MUST zostać odrzucone, a raport MUST grupować takie QSO według kombinacji danych stacji, dla której brakuje lokalizacji w TQSL, z liczbą QSO.

#### Scenario: Brak pasującej lokalizacji
- **GIVEN** 7 oczekujących QSO stacji SP9ABC z lokatorem JO90aa i brak lokalizacji TQSL z tym znakiem i lokatorem
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW
- **THEN** 7 QSO ma nadal stan „do wysłania”, a raport podaje jedną brakującą kombinację (SP9ABC, JO90aa i pozostałe dane stacji) z liczbą 7 QSO

#### Scenario: Kilka pasujących lokalizacji
- **GIVEN** lokalizacje „Dom” i „Dom 2” z tym samym znakiem SP9ABC i lokatorem KN09ab i QSO stacji SP9ABC z lokatorem KN09ab
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW
- **THEN** QSO nie jest podpisane, a przyczyna w raporcie wymienia lokalizacje „Dom” i „Dom 2”

### Requirement: Zainstalowany TQSL
Do podpisu i wysyłki program SHALL używać zainstalowanego w systemie programu TQSL: na macOS i Linuksie jego biblioteki, a na Windows programu `tqsl` uruchamianego z wiersza poleceń. Program MUST NOT zawierać własnej kopii biblioteki TQSL. Gdy TQSL nie jest zainstalowany albo nie da się go użyć, sekcja LoTW MUST pokazywać, że do wysyłki do LoTW potrzebny jest zainstalowany TQSL, a polecenie wysyłki do LoTW MUST być niedostępne. Pobieranie potwierdzeń MAY działać bez TQSL.

#### Scenario: Brak TQSL w systemie
- **GIVEN** system bez zainstalowanego TQSL
- **WHEN** użytkownik otwiera sekcję LoTW
- **THEN** sekcja informuje, że do wysyłki do LoTW potrzebny jest zainstalowany TQSL, a polecenie wysyłki do LoTW jest niedostępne

### Requirement: Wskazanie instalacji TQSL
Sekcja LoTW SHALL mieć pole „Katalog TQSL” z wyborem katalogu, w którym zainstalowany jest program TQSL. Puste pole MUST oznaczać, że program szuka TQSL w typowych miejscach instalacji danego systemu. Wskazany katalog MUST być używany zamiast typowych miejsc, a zmiana pola MUST od razu odświeżać stan sekcji (wersja TQSL albo komunikat o braku), bez ponownego uruchamiania programu. Ustawienie MUST być zapamiętane po ponownym uruchomieniu programu.

#### Scenario: TQSL w nietypowym katalogu
- **GIVEN** Windows z TQSL zainstalowanym w `D:\Radio\TrustedQSL`
- **WHEN** użytkownik wskazuje ten katalog w polu „Katalog TQSL”
- **THEN** sekcja LoTW pokazuje wersję TQSL i listę lokalizacji stacji

#### Scenario: Katalog bez TQSL
- **GIVEN** pole „Katalog TQSL” wskazuje katalog bez biblioteki TQSL
- **WHEN** użytkownik otwiera sekcję LoTW
- **THEN** sekcja informuje, że we wskazanym katalogu nie ma TQSL, a polecenie wysyłki do LoTW jest niedostępne

### Requirement: Brak certyfikatu albo lokalizacji
Gdy TQSL jest zainstalowany, ale nie ma żadnej lokalizacji stacji z ważnym certyfikatem, sekcja LoTW SHALL to wskazać i wyjaśnić, że certyfikat i lokalizację przygotowuje się w TQSL. Polecenie wysyłki do LoTW MUST być wtedy niedostępne, a pobieranie potwierdzeń MAY działać.

#### Scenario: TQSL bez lokalizacji
- **GIVEN** zainstalowany TQSL z certyfikatem, ale bez lokalizacji stacji
- **WHEN** użytkownik otwiera sekcję LoTW
- **THEN** sekcja informuje, że trzeba utworzyć lokalizację stacji w TQSL, a polecenie wysyłki do LoTW jest niedostępne

### Requirement: Podpis i wysyłka do LoTW
Polecenie „Wyślij oczekujące do LoTW” SHALL wziąć oczekujące QSO wszystkich znaków stacji, podpisać każde certyfikatem dobranej dla niego lokalizacji i wysłać do LoTW jeden podpisany plik na lokalizację. QSO bez znaku stacji MUST zostać pominięte z liczbą w raporcie. Gdy LoTW przyjmie plik, jego QSO MUST dostać stan „wysłane”. Gdy go odrzuci, jego QSO nie zmieniają stanu, a raport podaje komunikat LoTW.

#### Scenario: Przyjęty plik
- **GIVEN** 12 QSO do wysłania ze znakiem stacji SP9ABC i lokalizacja „Dom” z ważnym certyfikatem SP9ABC
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW, a LoTW przyjmuje plik
- **THEN** 12 QSO ma stan LoTW „wysłane” z dzisiejszą datą

### Requirement: Przerwana wysyłka do LoTW
Gdy wysyłka kolejnego pliku do LoTW się nie uda, QSO z plików już przyjętych SHALL zachować stan „wysłane”, a pozostałe QSO MUST zostać „do wysłania”.

#### Scenario: Błąd sieci przy drugim pliku
- **GIVEN** oczekujące QSO dobrane do lokalizacji „Dom” i „Działka”
- **WHEN** LoTW przyjmuje plik lokalizacji „Dom”, a wysyłka pliku lokalizacji „Działka” kończy się błędem sieci
- **THEN** QSO lokalizacji „Dom” mają stan „wysłane”, a QSO lokalizacji „Działka” nadal „do wysłania”

### Requirement: QSO, których nie da się podpisać
Program SHALL odrzucić z przyczyną, bez podpisu, QSO, dla którego dobrana lokalizacja nie ma certyfikatu z okresem QSO obejmującym datę QSO. QSO, które TQSL rozpoznaje jako już wysłane, MUST mieć wynik „już obecne”. QSO, którego TQSL nie podpisał z innej przyczyny, MUST zostać do wysłania, a raport MUST podawać przyczynę od TQSL.

#### Scenario: QSO sprzed certyfikatu
- **GIVEN** certyfikat ważny od 2020-01-01 i QSO do wysłania z 2019-06-01
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW
- **THEN** QSO ma nadal stan „do wysłania”, a raport podaje, że data jest poza okresem ważności certyfikatu

### Requirement: Wynik każdego QSO na Windows
Na Windows program SHALL ustalać wynik każdego QSO z wyjścia programu `tqsl`, a nie z samego kodu wyjścia, który dotyczy całego pliku. QSO, którego wyniku nie da się ustalić, gdy TQSL nic nie wysłał, MUST zostać do wysłania.

#### Scenario: Część QSO już wysłana przez TQSL na Windows
- **GIVEN** Windows, 10 QSO do wysłania, z których 3 TQSL wysłał już wcześniej
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW, a LoTW przyjmuje plik
- **THEN** 7 QSO ma stan „wysłane”, a 3 mają wynik „już obecne” i też stan „wysłane”

#### Scenario: QSO odrzucone przez TQSL na Windows
- **GIVEN** Windows i 2 QSO do wysłania, z których jedno TQSL odrzuca przy sprawdzaniu
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW
- **THEN** jedno QSO ma stan „wysłane”, a odrzucone ma nadal stan „do wysłania”, a raport podaje przyczynę od TQSL

#### Scenario: Wynik bez opisu QSO na Windows
- **GIVEN** Windows i QSO do wysłania, a TQSL kończy się kodem „brak QSO do wysłania” bez opisu tego QSO
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW
- **THEN** QSO ma nadal stan „do wysłania”, a raport podaje, że TQSL nie podpisał QSO i nie podał przyczyny

### Requirement: Hasło klucza prywatnego
Gdy klucz prywatny certyfikatu jest chroniony hasłem, program SHALL użyć hasła z sekcji LoTW. Brak albo błąd hasła MUST przerwać wysyłkę przed podpisaniem, z komunikatem o haśle klucza, bez zmiany stanów QSO.

#### Scenario: Błędne hasło klucza
- **GIVEN** certyfikat z kluczem chronionym hasłem i błędne hasło w sekcji LoTW
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW
- **THEN** program nic nie wysyła i informuje o błędnym haśle klucza prywatnego

### Requirement: Pobieranie raportu LoTW
Polecenie „Pobierz potwierdzenia z LoTW” SHALL pobrać z LoTW raport potwierdzeń dla wszystkich znaków konta LoTW, otrzymanych od dnia ostatniego udanego pobrania (przy pierwszym: wszystkich), ze szczegółami QSL, i zastosować go jako import potwierdzeń LoTW. Odpowiedź, która nie jest raportem ADIF, MUST NOT zmienić żadnego QSO.

#### Scenario: Nowe potwierdzenia
- **GIVEN** niepotwierdzone QSO z J61SY na 160M w FT8 i raport LoTW z potwierdzeniem tego QSO
- **WHEN** użytkownik pobiera potwierdzenia z LoTW
- **THEN** QSO ma potwierdzenie LoTW z datą z raportu

#### Scenario: Błędny login do LoTW
- **GIVEN** konto LoTW z błędnym hasłem
- **WHEN** użytkownik pobiera potwierdzenia, a LoTW zwraca stronę z informacją o błędnym loginie
- **THEN** program pokazuje, że dane logowania zostały odrzucone, a log się nie zmienia

### Requirement: Wpisy LoTW w Dzienniku
OxiLog SHALL dodawać wpisy: INFO z wersją TQSL, sposobem użycia (biblioteka albo program `tqsl`) i liczbą lokalizacji przy pierwszym użyciu w sesji, INFO z liczbą podpisanych QSO dla każdej lokalizacji przed wysyłką i ERROR, gdy TQSL nie da się użyć albo podpis lub wysyłka się nie powiodły; na Windows wpis ERROR podaje kod wyjścia `tqsl` i jego znaczenie. Wpisy MUST NOT zawierać haseł, także hasła klucza przekazywanego programowi `tqsl`.

#### Scenario: Brak TQSL
- **WHEN** program nie może użyć zainstalowanego TQSL
- **THEN** Dziennik ma wpis ERROR z przyczyną, a sekcja LoTW wskazuje brak TQSL

### Requirement: Ostrzeżenia LoTW w Dzienniku
Program SHALL dodawać wpis WARN dla każdej brakującej kombinacji danych stacji z liczbą QSO oraz wpis WARN dla każdego innego QSO odrzuconego przed podpisem (znak, czas, przyczyna).

#### Scenario: Brakująca kombinacja w Dzienniku
- **GIVEN** 7 oczekujących QSO stacji SP9ABC z lokatorem JO90aa bez pasującej lokalizacji w TQSL
- **WHEN** użytkownik wysyła oczekujące QSO do LoTW
- **THEN** Dziennik ma jeden wpis WARN z tą kombinacją danych stacji i liczbą 7 QSO

### Requirement: Tabela lokalizacji stacji
Lista lokalizacji stacji TQSL w sekcji LoTW SHALL być tabelą z nagłówkami i jednym wierszem na lokalizację: nazwa, znak, lokator, DXCC, strefy CQ i ITU, IOTA i certyfikat. Puste pole MUST być oznaczone „—”, a brak ważnego certyfikatu z kluczem wyróżniony. Stan i powiat MUST mieć kolumnę tylko wtedy, gdy ma je któraś lokalizacja. W domyślnym rozmiarze okna wszystkie kolumny MUST być widoczne.

#### Scenario: Dwie lokalizacje w tabeli
- **GIVEN** TQSL z lokalizacją „Dom” (SP9ABC, KN09ab, DXCC 269, CQ 15, ITU 28) z ważnym certyfikatem i „Działka” (SP9ABC/P, KO00cd, DXCC 269) bez certyfikatu
- **WHEN** użytkownik otwiera sekcję LoTW
- **THEN** tabela ma dwa wiersze, strefy i IOTA lokalizacji „Działka” to „—”, tylko ona ma wyróżniony brak certyfikatu, a kolumny stanu i powiatu nie ma

#### Scenario: Lokalizacja ze stanem
- **GIVEN** TQSL z lokalizacją W1AW w stanie CT i lokalizacją SP9ABC
- **WHEN** użytkownik otwiera sekcję LoTW
- **THEN** tabela ma kolumnę stanu i powiatu z CT dla W1AW i „—” dla SP9ABC

#### Scenario: Długa nazwa
- **GIVEN** lokalizacja z nazwą szerszą niż kolumna
- **WHEN** użytkownik otwiera sekcję LoTW
- **THEN** nazwa jest w jednej linii i kończy się „…”, a pozostałe kolumny są widoczne
