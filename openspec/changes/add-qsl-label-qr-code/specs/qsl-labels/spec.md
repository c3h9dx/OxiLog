# Zmiany specyfikacji

## ADDED Requirements

### Requirement: Przełącznik kodu QR
Okno „Drukuj karty QSL” SHALL mieć przełącznik „Kod QR” obok pola „Droga”. Przełącznik MUST decydować o kodzie QR na wszystkich naklejkach wydruku i na podglądzie. Domyślnie MUST być wyłączony, a wybór MUST być zapamiętany lokalnie. Zmiana MUST od razu przeliczyć liczbę naklejek i stron.

#### Scenario: Pierwsze otwarcie okna
- **GIVEN** ustawienia bez zapisanego wyboru
- **WHEN** operator otwiera okno
- **THEN** przełącznik „Kod QR” jest wyłączony, a naklejki wyglądają jak bez tej funkcji

#### Scenario: Włączenie kodu QR
- **GIVEN** arkusz Avery L7160 i 5 kart w kolejce dla OK1XYZ z tego samego znaku stacji i lokatora
- **WHEN** operator włącza „Kod QR”
- **THEN** okno podaje 2 naklejki zamiast 1, a obie mają kod QR

#### Scenario: Wybór po ponownym uruchomieniu
- **WHEN** operator włącza „Kod QR” i uruchamia program ponownie
- **THEN** przełącznik jest włączony

### Requirement: Dane w kodzie QR
Kod QR SHALL zawierać tekst: wiersz `From: <znak stacji> Via: <manager> To: <znak korespondenta>`, a potem po jednym wierszu na każdą łączność naklejki: `Date: DD.MM.RR Time: GG:MM Band: <pasmo> Mode: <emisja> RST: <raport> QSL: <TNX albo PSE>`. Bez managera MUST nie być części `Via:`. Czas MUST być w UTC, pasmo małymi literami, a emisja i raport takie jak w tabeli naklejki. `TNX` MUST oznaczać otrzymaną kartę korespondenta w tej łączności.

#### Scenario: Jedna łączność bez managera
- **GIVEN** QSO SP9XYZ z DL1ABC z 2026-12-01 12:34 UTC na 20M, CW, z raportem 599 i bez karty od korespondenta
- **WHEN** program tworzy naklejkę z kodem QR
- **THEN** kod zawiera dwa wiersze: `From: SP9XYZ To: DL1ABC` i `Date: 01.12.26 Time: 12:34 Band: 20m Mode: CW RST: 599 QSL: PSE`

#### Scenario: Manager i otrzymana karta
- **GIVEN** naklejka z managerem DL9XYZ i dwiema łącznościami z DL1ABC, z których druga ma otrzymaną kartę QSL
- **WHEN** program tworzy naklejkę z kodem QR
- **THEN** pierwszy wiersz to `From: SP9XYZ Via: DL9XYZ To: DL1ABC`, wiersz pierwszej łączności kończy się na `QSL: PSE`, a drugiej na `QSL: TNX`

### Requirement: Czytelność kodu QR
Kod QR SHALL mieć na naklejce biały margines co najmniej 4 modułów i moduł co najmniej 0,35 mm. Kod MUST mieścić się w całości na naklejce i MUST NOT nachodzić na teksty.

#### Scenario: Pełna naklejka
- **GIVEN** arkusz Avery L7160 i naklejka z 3 łącznościami oraz managerem
- **WHEN** program tworzy arkusz z kodami QR
- **THEN** kod odczytany z obrazu strony ma dokładnie dane tej naklejki, a wszystkie teksty naklejki są poza kodem

### Requirement: Naklejka bez miejsca na kod
Gdy kod nawet jednej łączności nie mieści się na naklejce, program SHALL wydrukować ją bez kodu QR. Okno MUST podać przed drukiem liczbę takich naklejek, a po wysłaniu do druku albo otwarciu PDF Dziennik MUST dostać wpis WARN `QSL labels: QR code does not fit: labels=<liczba>`, bez znaków korespondentów.

#### Scenario: Bardzo długi manager
- **GIVEN** włączony „Kod QR”, arkusz naklejek 40 × 20 mm i dwie karty, z których jedna ma managera z 200 znakami
- **WHEN** operator drukuje karty
- **THEN** jedna naklejka ma kod QR, druga tylko teksty, okno informuje o 1 naklejce bez kodu, a Dziennik ma wpis WARN `QSL labels: QR code does not fit: labels=1`

### Requirement: Podgląd naklejki
Okno SHALL pokazywać na górze prawej kolumny, nad wyborem arkusza, podgląd naklejki pozycji zaznaczonej na liście kart, z tymi samymi tekstami, układem i kodem QR co na wydruku. Kliknięcie pozycji MUST ją zaznaczyć i wyróżnić, bez zmiany jej wyboru do druku. Po otwarciu okna, a także gdy zaznaczona pozycja znika z listy, MUST być zaznaczona pierwsza pozycja. Pozycja z kilkoma naklejkami MUST pozwalać przejść do każdej z nich.

#### Scenario: Zaznaczenie pozycji
- **GIVEN** lista z DL1ABC i 5X7W, obie wybrane do druku
- **WHEN** operator klika pozycję 5X7W
- **THEN** podgląd pokazuje naklejkę 5X7W, a obie pozycje są nadal wybrane do druku

#### Scenario: Podgląd z kodem QR
- **GIVEN** podgląd naklejki DL1ABC bez kodu
- **WHEN** operator włącza „Kod QR”
- **THEN** podgląd pokazuje naklejkę DL1ABC z kodem QR o tych samych danych co na wydruku

#### Scenario: Pozycja na kilku naklejkach
- **GIVEN** arkusz Avery L7160 bez kodu QR i zaznaczona pozycja OK1XYZ z 7 łącznościami
- **WHEN** operator przechodzi do następnej naklejki
- **THEN** podgląd pokazuje naklejkę 2 z 2 z dwiema najnowszymi łącznościami

#### Scenario: Zaznaczona pozycja poza filtrem
- **GIVEN** zaznaczona pozycja 5X7W z drogą direct
- **WHEN** operator wybiera drogę „biuro”
- **THEN** zaznaczona jest pierwsza pozycja z biura i podgląd pokazuje jej naklejkę

#### Scenario: Miejsce podglądu
- **GIVEN** okno w najmniejszym rozmiarze, własny format arkusza i pytanie o oznaczenie kart
- **WHEN** okno pokazuje podgląd naklejki
- **THEN** podgląd jest na samej górze prawej kolumny, pod nim jest wybór arkusza i cały rysunek arkusza, a lista kart ma całą wysokość lewej kolumny nad pytaniem

#### Scenario: Brak podglądu
- **WHEN** lista kart jest pusta albo wymiary arkusza są niepoprawne
- **THEN** okno nie pokazuje podglądu

## MODIFIED Requirements

### Requirement: Podział na naklejki
Jedna naklejka SHALL zawierać łączności o tym samym znaku korespondenta, managerze, drodze, efektywnym znaku stacji i własnym lokatorze, od najstarszej. Łączności ponad pojemność naklejki MUST trafić na następną. Pojemność wynika z wysokości naklejki i MUST wynosić od 1 do 5, a z kodem QR najwyżej 3 i tyle, ile mieści czytelny kod. Naklejki MUST być ułożone według drogi, a w niej według odbiorcy karty: managera albo korespondenta.

#### Scenario: Kilka łączności z jedną stacją
- **GIVEN** arkusz Avery L7160 i 7 kart w kolejce dla OK1XYZ z tego samego znaku stacji i lokatora
- **WHEN** program dzieli karty na naklejki
- **THEN** pierwsza naklejka ma 5 najstarszych łączności, a druga 2

#### Scenario: Kilka łączności z kodem QR
- **GIVEN** arkusz Avery L7160, włączony „Kod QR” i 7 kart w kolejce dla OK1XYZ z tego samego znaku stacji i lokatora
- **WHEN** program dzieli karty na naklejki
- **THEN** naklejki mają kolejno 3, 3 i 1 łączność, od najstarszej

#### Scenario: Łączność z terenu
- **GIVEN** karty dla DL1ABC z łączności spod SP9XYZ i spod SP9XYZ/P
- **WHEN** program dzieli karty na naklejki
- **THEN** każdy znak stacji ma osobną naklejkę

#### Scenario: Wspólny manager
- **GIVEN** karty przez biuro dla 5X7W i J51A z managerem DL9XYZ oraz dla F5ABC bez managera
- **WHEN** program układa naklejki
- **THEN** naklejki 5X7W i J51A są obok siebie, przed F5ABC
