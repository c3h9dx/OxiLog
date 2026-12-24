# Projekt: prostsze karty CAT i Serwisy

## Context

- `RigSettings` ma osobno `enabled` i `connection` (`Rigctld` albo `Direct`). Od `enabled` zależą subskrypcja zadania radia, pasek stanu, przestrajanie i CW.
- Połączenie bezpośrednie bez modelu kończy się dziś błędem, który program ponawia.
- `secret_field_text` dodaje `secret-protection-note` do każdego pola hasła, klucza i tokenu, a `secret-reenter` tylko przy wartości, której nie da się odszyfrować.
- `StationData::describe` tworzy tekst lokalizacji dla sekcji LoTW, raportu wysyłki i Dziennika.

## Goals / Non-Goals

**Goals:**

- Ustawienie radia bez kombinacji, które nic nie znaczą (np. wybrany sposób przy wyłączonym sterowaniu).

**Non-Goals:**

- Zmiana zadania radia i protokołów.

## Decisions

### D1. Lista sposobu sterowania

Trzy przyciski wyboru zapisują dwa istniejące pola: „Brak” ustawia `enabled = false`, a pozostałe `enabled = true` i `connection`. Zmiana stanu włączenia zapisuje ten sam wpis INFO co dziś. Parametry obu sposobów zostają w ustawieniach po przejściu na „Brak”.

Alternatywa: wartość `None` w `RigConnection` i usunięcie `enabled`. Jedno pole byłoby czystsze, ale istniejący plik z `enabled: false` i zapisanym sposobem włączyłby radio po aktualizacji.

Przy „Brak” karta kończy się na liście: bez adresu, modelu i odstępu odczytu. Bez biblioteki Hamlib „Bezpośrednio” jest niedostępne z przyczyną, tak jak dziś.

### D2. Bezpośrednio bez modelu

Wybór sposobu od razu włącza sterowanie, więc model może być jeszcze pusty. Zadanie radia nie startuje, dopóki go nie ma, a karta pokazuje „Wybierz model radia”. Pusty port nie wstrzymuje łączenia, bo część modeli (np. Dummy) go nie potrzebuje.

### D3. Nazwa CAT

Zmienia się napis zakładki. `SettingsTab::Radio` i klucze tłumaczeń zostają, bo nazwa w kodzie jest nadal prawdziwa.

### D4. Hasła

`secret_field_text` traci stałą informację, a `secret-protection-note` znika z tłumaczeń. README opisuje w sekcji Ustawienia, że hasła są zaszyfrowane kluczem kopii programu i że kopia całego katalogu danych zawiera też ten klucz.

### D5. Tabela lokalizacji

- Kolumny: Nazwa, Znak, Lokator, DXCC, CQ, ITU, IOTA, Certyfikat. Kolumna „Stan, powiat” jest przed certyfikatem tylko wtedy, gdy ma je co najmniej jedna lokalizacja.
- Nazwa zajmuje pozostałą szerokość i jest skracana przez `Ellipsis`, pozostałe kolumny mają stałe szerokości. Puste pole to „—”.
- Certyfikat to „ważny” albo „brak” w kolorze ostrzeżenia, z dymkiem „bez ważnego certyfikatu z kluczem”.
- Wiersze mają paski jak inne tabele. Tabela ma wysokość wszystkich wierszy i przewija się z kartą.
- Dane bierze z `StationData::of_location`. `describe` zostaje dla raportu i Dziennika, bo podaje nazwy pól TQSL.

## Risks / Trade-offs

- [Wybór „Bezpośrednio” od razu otwiera port z zapisanymi wcześniej parametrami] → tak działają dziś zmiany parametrów przy włączonym sterowaniu; „Brak” zwalnia port.
- [Mniej osób dowie się, że klucz jest w tym samym katalogu co hasła] → opis w README.
- [Wąska kolumna nazwy przy widocznym stanie i powiecie] → skracanie „…”; test szerokości z lokalizacją z USA.
