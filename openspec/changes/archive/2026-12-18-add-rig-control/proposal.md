# Proposal

## Why

Dziś częstotliwość i emisję wpisuje się w New QSO ręcznie. Przy pracy z Clusterem, Band Mapą i w teamie program musi wiedzieć, gdzie naprawdę stoi radio: Band Map ustawia środek skali na częstotliwości operatora, a obecność stanowisk wysyła ją reszcie teamu. To zmiana, od której zależą kolejne okna, dlatego jest druga w kolejności.

## What Changes

- **Połączenie z radiem przez Hamlib `rigctld`**: program łączy się po TCP z działającym `rigctld` (domyślnie `localhost:4532`) i co chwilę odczytuje częstotliwość i emisję. `rigctld` obsługuje setki modeli radiotelefonów; program nie mówi bezpośrednio protokołami producentów.
- **Pasmo z częstotliwości**: wpisanie częstotliwości (ręcznie albo z radia) samo ustawia pasmo.
- **New QSO podąża za radiem**: zmiana częstotliwości albo emisji w radiu od razu zmienia pola częstotliwości, pasma i emisji. Ręczna zmiana pola jest możliwa i obowiązuje do następnej zmiany w radiu.
- **Przestrajanie radia z programu**: polecenie ustawienia częstotliwości i emisji, z którego skorzystają Cluster i Band Map (kliknięcie spotu).
- **Stan połączenia w pasku stanu** okna głównego oraz automatyczne ponowne łączenie po utracie połączenia.
- **Karta Radio w Ustawieniach**: włączenie, adres i port `rigctld`, częstość odczytu.
- Poza zakresem: uruchamianie `rigctld` przez program, wybór modelu radia i portu szeregowego w programie, kilka radiotelefonów naraz (SO2R), nadawanie CW (w `add-entry-layouts`), PTT.

## Capabilities

### New Capabilities

- `rig-control`: połączenie z radiem przez `rigctld`, odczyt częstotliwości i emisji, wpływ na pola New QSO, przestrajanie radia, stan połączenia, karta Radio w Ustawieniach.

### Modified Capabilities

- `qso-entry`: nowe wymaganie: pasmo ustawia się samo z wpisanej częstotliwości (także przy wpisie ręcznym). Zachowanie pól po zapisie QSO się nie zmienia; podążanie za radiem opisuje `rig-control`.

## Impact

- **Kod aplikacji** (`crates/app`): klient protokołu `rigctld` (tekstowy, TCP) jako zadanie tokio, stan radia w aplikacji, karta Radio, wskaźnik w pasku stanu, tłumaczenia pl i en.
- **Rdzeń** (`crates/core`): nowe funkcje bez UI, z testami: pasmo z częstotliwości według zakresów pasm ADIF (dziś pasmo wpisuje się ręcznie) oraz odwzorowanie emisji Hamlib na emisję w logu. Z pasma z częstotliwości skorzystają też Cluster i Band Map.
- **Zależności**: brak nowych (tokio ma TCP).
- **Wymaganie dla użytkownika**: zainstalowany Hamlib i uruchomiony `rigctld` z właściwym modelem radia; opis w README.
- **Bezczynność procesora**: odczyt co 250–1000 ms budzi zadanie sieciowe, ale interfejs przerysowuje się tylko przy zmianie wartości.
