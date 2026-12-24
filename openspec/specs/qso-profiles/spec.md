# qso-profiles Specification

## Purpose

Profil QSO opisuje konfigurację i lokalizację stacji (znak stacji, lokalizacja, referencje programów dyplomowych) i dostarcza tych danych wszystkim QSO, które są z nim powiązane.

## Requirements

### Requirement: Pola Profilu QSO
Profil QSO SHALL zawierać nazwę, znak stacji oraz pola stacji: lokator, lokatory graniczne (`MY_VUCC_GRIDS`), QTH, DXCC, strefę CQ, strefę ITU, województwo, powiat, referencje SOTA, POTA, WWFF i IOTA, inny program lub wydarzenie (`MY_SIG`) z referencją (`MY_SIG_INFO`) i identyfikator zawodów (`CONTEST_ID`). Profil MUST NOT zawierać mocy, sprzętu, anteny, współrzędnych ani wysokości n.p.m. Pola stacji MAY pozostać puste.

#### Scenario: Utworzenie Profilu QSO aktywacji
- **WHEN** użytkownik tworzy Profil QSO o nazwie „SOTA SP/BZ-001” ze znakiem SP9XYZ/P, lokatorem KN09ab i referencją SOTA SP/BZ-001
- **THEN** program zapisuje Profil QSO z tymi wartościami i pokazuje go na liście Profili QSO

#### Scenario: Profil QSO nie zawiera operatora
- **WHEN** użytkownik tworzy albo edytuje Profil QSO
- **THEN** program nie pokazuje pola operatora, a wybór Profilu QSO nie zmienia operatora sesji

#### Scenario: Brak znaku stacji
- **WHEN** użytkownik próbuje zapisać Profil QSO bez znaku stacji
- **THEN** program odmawia zapisu i wskazuje brakujące pole

#### Scenario: Identyfikator zawodów jak pozostałe pola profilu
- **GIVEN** profil z identyfikatorem CQ-WW-CW i dwa powiązane QSO, z których jedno nadpisuje identyfikator na SP-DX
- **WHEN** użytkownik zmienia identyfikator profilu na ARRL-DX-CW i potwierdza zmianę
- **THEN** QSO dziedziczące ma identyfikator ARRL-DX-CW, a QSO z nadpisaniem zachowuje SP-DX

### Requirement: Aktywny Profil QSO
Program SHALL pozwalać wskazać jeden aktywny Profil QSO. Każde nowo zapisane QSO MUST zostać powiązane z Profilem QSO, który był aktywny w chwili zapisu.

#### Scenario: Przełączenie na Profil QSO aktywacji i z powrotem
- **GIVEN** aktywny Profil QSO „Domyślny”
- **WHEN** użytkownik wybiera Profil QSO „SOTA SP/BZ-001”, zapisuje QSO, a potem wraca do „Domyślny” i zapisuje kolejne QSO
- **THEN** pierwsze QSO jest powiązane z „SOTA SP/BZ-001”, a drugie z „Domyślny”

### Requirement: Przywrócenie aktywnego Profilu QSO
Program SHALL zapamiętywać ostatnio aktywny Profil QSO osobno dla każdego logu i po otwarciu logu, także przy starcie programu, MUST ustawić ten profil jako aktywny. Gdy zapamiętanego profilu nie ma już w logu albo log jest otwierany pierwszy raz, program MUST zostawić log bez aktywnego profilu. Wybór profilu MUST NOT zmieniać operatora sesji ani pomijać wyboru operatora w trybie multi-op.

#### Scenario: Start programu z ostatnim profilem
- **GIVEN** log z profilami „Domyślny” i „SOTA”, w którym przed zamknięciem programu aktywny był „SOTA”
- **WHEN** użytkownik uruchamia program, a ten otwiera ostatnio używany log
- **THEN** aktywny jest Profil QSO „SOTA” i można zapisać QSO bez wybierania profilu

#### Scenario: Osobny profil dla każdego logu
- **GIVEN** log A z ostatnio aktywnym profilem „Dom” i log B z ostatnio aktywnym profilem „Zawody”
- **WHEN** użytkownik otwiera log B, a potem log A
- **THEN** po otwarciu logu B aktywny jest „Zawody”, a po otwarciu logu A aktywny jest „Dom”

#### Scenario: Usunięty profil
- **GIVEN** log, którego ostatnio aktywny profil „SOTA” usunięto w innej kopii programu
- **WHEN** użytkownik otwiera ten log
- **THEN** log nie ma aktywnego profilu, a New QSO informuje o braku profilu jak dotąd

### Requirement: Edycja Profilu QSO zmienia powiązane QSO
Edycja pola Profilu QSO SHALL zmienić wartość efektywną tego pola we wszystkich powiązanych QSO, które go nie nadpisały. Gdy z profilem są powiązane QSO, program MUST przed zapisem ostrzec, ilu QSO dotyczy zmiana, i wymagać potwierdzenia.

#### Scenario: Poprawka lokatora po aktywacji
- **GIVEN** Profil QSO z lokatorem KN09ab i 30 powiązanych QSO, z których 2 mają nadpisany lokator
- **WHEN** użytkownik zmienia lokator profilu na KN09ac i potwierdza ostrzeżenie
- **THEN** 28 QSO ma lokator KN09ac, a 2 QSO zachowują swoje nadpisane wartości

#### Scenario: Rezygnacja po ostrzeżeniu
- **WHEN** użytkownik edytuje Profil QSO z powiązanymi QSO i nie potwierdza ostrzeżenia
- **THEN** Profil QSO i powiązane QSO pozostają bez zmian

### Requirement: Przywracanie danych z Profilu QSO
Program SHALL udostępniać jedną akcję, która usuwa nadpisania pól Profilu QSO we wszystkich powiązanych QSO, tak że ich wartości efektywne znów pochodzą z profilu. Przed wykonaniem program MUST ostrzec, ilu QSO dotyczy akcja, i wymagać potwierdzenia.

#### Scenario: Usunięcie nadpisań
- **GIVEN** Profil QSO z referencją SOTA SP/BZ-001 i QSO, w którym referencję nadpisano na SP/BZ-002
- **WHEN** użytkownik wykonuje akcję przywracania danych z profilu i ją potwierdza
- **THEN** QSO ma referencję SOTA SP/BZ-001

### Requirement: Blokada Profilu QSO
Program SHALL pozwalać zablokować Profil QSO przed edycją i zawsze tę blokadę zdjąć. Dopóki profil jest zablokowany, program MUST odmawiać zmiany jego pól, akcji przywracania danych z profilu i usunięcia profilu.

#### Scenario: Próba edycji zablokowanego profilu
- **GIVEN** zablokowany Profil QSO
- **WHEN** użytkownik próbuje zmienić jego lokator
- **THEN** program odmawia zmiany i informuje o blokadzie

#### Scenario: Zdjęcie blokady
- **GIVEN** zablokowany Profil QSO
- **WHEN** użytkownik zdejmuje blokadę i zmienia lokator
- **THEN** program zapisuje zmianę zgodnie z zasadami edycji Profilu QSO

#### Scenario: Logowanie na zablokowanym profilu
- **GIVEN** aktywny, zablokowany Profil QSO
- **WHEN** użytkownik zapisuje nowe QSO
- **THEN** QSO zostaje zapisane i powiązane z tym profilem

### Requirement: Usuwanie Profilu QSO razem z QSO
Program SHALL pozwalać usunąć Profil QSO razem ze wszystkimi powiązanymi QSO. Przed usunięciem program MUST pokazać, ile QSO zostanie usuniętych, i wymagać potwierdzenia.

#### Scenario: Usunięcie profilu testowego
- **GIVEN** Profil QSO z 5 powiązanymi QSO
- **WHEN** użytkownik wybiera usunięcie profilu razem z QSO i potwierdza
- **THEN** profil i jego 5 QSO znikają z logu

### Requirement: Usuwanie Profilu QSO z zachowaniem QSO
Program SHALL pozwalać usunąć Profil QSO z zachowaniem QSO. Każde powiązane QSO MUST wtedy otrzymać na stałe wartości efektywne pól profilu z chwili usunięcia i przestać być powiązane z jakimkolwiek profilem.

#### Scenario: QSO zachowują dane usuniętego profilu
- **GIVEN** Profil QSO ze znakiem SP9XYZ/P i lokatorem KN09ab oraz QSO z nadpisanym lokatorem KN09ac
- **WHEN** użytkownik usuwa profil z zachowaniem QSO
- **THEN** QSO ma znak SP9XYZ/P i lokator KN09ac, nie jest powiązane z żadnym profilem, a profil nie istnieje

#### Scenario: Profil nie może być aktywny po usunięciu
- **GIVEN** aktywny Profil QSO
- **WHEN** użytkownik usuwa go dowolną ścieżką
- **THEN** program wymaga wskazania innego aktywnego Profilu QSO przed zapisem kolejnego QSO

### Requirement: Lokatory graniczne w Profilu QSO
Lokatory graniczne profilu SHALL być puste albo wskazywać dwa pola o wspólnej krawędzi lub cztery o wspólnym narożniku. Program MUST zapisywać je wielkimi literami, po przecinku, bez spacji. Gdy profil ma też lokator, lista MUST zawierać jego pierwsze cztery znaki. W przeciwnym razie program MUST odmówić zapisu profilu i wskazać pole.

#### Scenario: Stacja na granicy pól
- **WHEN** użytkownik zapisuje Profil QSO z lokatorem KN09xm i lokatorami granicznymi „kn09, kn19”
- **THEN** profil ma lokatory graniczne KN09,KN19, a powiązane QSO bez nadpisania je dziedziczą

#### Scenario: Niesąsiadujące pola w profilu
- **WHEN** użytkownik próbuje zapisać Profil QSO z lokatorami granicznymi KN09,KN29
- **THEN** program odmawia zapisu i wskazuje pole lokatorów granicznych

#### Scenario: Lista bez lokatora profilu
- **WHEN** użytkownik próbuje zapisać Profil QSO z lokatorem JO90 i lokatorami granicznymi KN09,KN19
- **THEN** program odmawia zapisu i podaje, że lista nie zawiera lokatora profilu

### Requirement: Zakresy DXCC i stref w Profilu QSO
Program MUST odmówić zapisu Profilu QSO i wskazać pole, gdy DXCC nie jest liczbą od 0 do 999, strefa CQ od 1 do 40 albo strefa ITU od 1 do 90. Puste pole MUST być dozwolone.

#### Scenario: Strefa CQ spoza zakresu
- **GIVEN** zapisany Profil QSO ze strefą CQ 15
- **WHEN** użytkownik zmienia w nim strefę CQ na 99 i zapisuje
- **THEN** profil pozostaje bez zmian, a program wskazuje strefę CQ

#### Scenario: Puste strefy
- **WHEN** użytkownik zapisuje Profil QSO ze znakiem SP9XYZ bez DXCC i stref
- **THEN** program zapisuje profil
