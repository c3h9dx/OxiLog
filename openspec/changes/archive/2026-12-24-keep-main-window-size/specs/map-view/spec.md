# Zmiany specyfikacji

## ADDED Requirements

### Requirement: Napisy na małej mapie
Napisy w rogach mapy MUST NOT wychodzić poza mapę ani nachodzić na siebie. Gdy nie mieszczą się oba, SHALL zniknąć napis z pogodą kosmiczną, a gdy nie mieści się sam napis z azymutem i odległością, także on. Po powiększeniu mapy napisy MUST wrócić.

#### Scenario: Miejsce na jeden napis
- **GIVEN** mapa, na której mieści się każdy z napisów osobno, ale nie oba naraz
- **WHEN** znane są pozycje obu stacji i pogoda kosmiczna
- **THEN** mapa pokazuje azymut i odległość, a pogody kosmicznej nie

#### Scenario: Brak miejsca na napisy
- **GIVEN** mapa węższa niż napis z azymutem i odległością
- **WHEN** znane są pozycje obu stacji
- **THEN** mapa pokazuje znaczniki i linie dróg bez napisów

#### Scenario: Powiększenie mapy
- **GIVEN** mapa bez napisów z braku miejsca
- **WHEN** użytkownik powiększa ją do 600 × 300 px
- **THEN** oba napisy są widoczne

## MODIFIED Requirements

### Requirement: Kierunek i odległość do korespondenta
Gdy znane są pozycje własnej stacji i korespondenta, okno Mapa SHALL łączyć je linią krótkiej drogi (short path) po kole wielkim i MUST pokazywać na mapie, w rogu, krótki napis z azymutem (w stopniach, od północy, krótką drogą) i odległością po kole wielkim (w kilometrach). Wyjątek: „Napisy na małej mapie”.

#### Scenario: Azymut i odległość
- **GIVEN** własna stacja w lokatorze JO90, korespondent w lokatorze JO62, mapa 600 × 300 px
- **WHEN** okno Mapa pokazuje obie pozycje
- **THEN** na mapie widać napis z azymutem około 300° i odległością około 471 km (środki pól: 19° E 50,5° N i 13° E 52,5° N)

### Requirement: Minimalny rozmiar Mapy
Okno Mapa (okno systemowe w trybie wielookienkowym albo ramka w trybie jednookienkowym) MUST NOT dać się zmniejszyć tak, by mapa była mniejsza niż 300 × 150 px. W trybie jednookienkowym przeciąganie podziału ramek MUST NOT zmniejszać ramki Mapy poniżej tego minimum, a okno główne MUST NOT dać się zmniejszyć tak, by ramka Mapy się nie mieściła. Mapa MAY być mniejsza tylko wtedy, gdy po zmianie układu ramek brakuje na nią miejsca w oknie głównym.

#### Scenario: Zmniejszanie okna systemowego Mapy
- **GIVEN** tryb wielookienkowy z otwartym oknem Mapa
- **WHEN** użytkownik zmniejsza okno Mapa, ile się da
- **THEN** mapa ma co najmniej 300 × 150 px i napis z azymutem jest widoczny

#### Scenario: Przeciąganie podziału ramek
- **GIVEN** tryb jednookienkowy z ramką Mapa obok ramki Log
- **WHEN** użytkownik przeciąga podział w stronę ramki Mapa
- **THEN** ramka Mapa nie zmniejsza się poniżej rozmiaru, przy którym mapa ma 300 × 150 px

#### Scenario: Zmniejszanie okna głównego
- **GIVEN** tryb jednookienkowy z ramką Mapa, w której mapa ma co najmniej 300 × 150 px
- **WHEN** użytkownik zmniejsza okno główne, ile się da
- **THEN** mapa w ramce ma co najmniej 300 × 150 px

#### Scenario: Zmniejszanie okna z małą Mapą
- **GIVEN** tryb jednookienkowy, w którym po upuszczeniu ramki mapa ma mniej niż 300 × 150 px
- **WHEN** użytkownik próbuje zmniejszyć okno główne
- **THEN** okno nie staje się mniejsze niż w chwili upuszczenia ramki

### Requirement: Indeks K i SFI
Okno Mapa SHALL pokazywać w prawym dolnym rogu mapy krótki napis z ważnymi wartościami planetarnego indeksu K (Kp), dobowego indeksu A (Ap) i strumienia słonecznego 10,7 cm (SFI), bez czasu pomiaru, z danych pobranych albo z lokalnej kopii. Liczby MUST mieć kropkę dziesiętną bez względu na język i ustawienia regionalne systemu. Wartość nieważna (wymaganie „Ważność pogody kosmicznej”) MUST NOT być pokazywana; gdy nieważne są wszystkie, napisu nie ma. Wyjątek: „Napisy na małej mapie”.

#### Scenario: Aktualne wartości
- **GIVEN** interfejs po polsku, pobrane dane: Kp 2,33 za okres 09–12 UTC, Ap 6 za wczoraj i SFI 145 z pomiaru o 20:00 UTC wczoraj, mapa 600 × 300 px, godzina 13:00 UTC
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** w prawym dolnym rogu mapy widać „K 2.3 · A 6 · SFI 145” bez czasu pomiaru

#### Scenario: Nieważny indeks K
- **GIVEN** lokalna kopia z Kp za okres zakończony o 12:00 UTC, ważnym Ap i ważnym SFI, brak sieci
- **WHEN** zegar pokazuje 15:31 UTC
- **THEN** napis pokazuje tylko A i SFI, bez K i bez oznaczenia „nieaktualne”

#### Scenario: Stare dane
- **GIVEN** lokalna kopia z pomiarami sprzed 2 dni i brak sieci
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** na mapie nie ma napisu z pogodą kosmiczną, a mapa działa normalnie

#### Scenario: Brak danych
- **GIVEN** pierwsze uruchomienie programu bez sieci, brak lokalnej kopii
- **WHEN** użytkownik otwiera okno Mapa
- **THEN** na mapie nie ma napisu z indeksem K i SFI, a mapa działa normalnie
