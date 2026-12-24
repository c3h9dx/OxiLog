# Design

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- `add-qsl-card-sending` daje kolumny `qsl_sent`, `qslsdate`, `qsl_sent_via` i `qsl_via`. Do druku idą QSO z `qsl_sent = 'Q'`.
- Próba `spikes/qsl-labels` potwierdziła: `krilla` tworzy stronę dokładnie A4 z osadzonymi czcionkami (ok. 34 kB), pięć łączności mieści się na naklejce 63,5 × 38,1 mm, a PDFKit pokazuje systemowe okno drukowania z podglądem i zwraca informację o anulowaniu. Udanego wydruku nie sprawdzono, bo drukarka była niedostępna.
- `krilla` nie pozwala zapisać w PDF podpowiedzi „drukuj bez skalowania”.
- W próbie okno drukowania blokowało wątek główny. W OxiLogu działają w nim iced i okna programu.
- `main_dialogs.rs` podpina już systemowe okna wyboru pliku do okna programu przez `window::run`.

## Goals / Non-Goals

**Goals:**

- Podział na naklejki i układ arkusza jako czyste funkcje, testowane bez drukarki i interfejsu.
- Jeden generator PDF dla wszystkich systemów; różni się tylko ostatni krok.
- Logowanie, radio i cluster działają także przy otwartym oknie drukowania.

**Non-Goals:**

- Edytor szablonu naklejki.
- Drukowanie bez udziału okna systemowego albo podglądu PDF.

## Decisions

### D1. Okno zawsze osobne

`WindowKind::QslPrint` jest zawsze osobnym oknem systemowym, jak Dyplomy: rysunek arkusza potrzebuje miejsca, a w ramce trybu jednookienkowego byłby za mały. Okno nie blokuje New QSO. Zamyka się razem z logiem i nie ma pozycji w menu Okno.

Listę kart daje zapytanie o QSO z `qsl_sent = 'Q'` z `qso_effective`, odświeżane po każdej zmianie QSO w logu.

### D2. Podział na naklejki

Jedna naklejka to łączności z tym samym: drogą, managerem, znakiem korespondenta, znakiem stacji i własnym lokatorem. Znak i lokator stacji są nadrukowane raz, więc muszą być wspólne. Nadmiar ponad pojemność przechodzi na następną naklejkę.

Kolejność: droga (biuro, direct, elektronicznie, brak), odbiorca (manager albo korespondent), znak korespondenta, czas. Karty dla jednego odbiorcy leżą więc obok siebie.

Rozważone: sortowanie według krajów, jak chcą niektóre biura. Odłożone, bo wymagania biur nie są ustalone.

### D3. Treść naklejki

Układ z próby: znak korespondenta i „via” managera, tabela Date, UTC, Band, Mode, RST (raport nadany), a na dole „de” znak stacji, lokator i „PSE QSL” albo „TNX QSL”. „TNX” jest tylko wtedy, gdy karta korespondenta przyszła we wszystkich łącznościach naklejki. Nad tabelą jest „Confirming our 2-way QSO”: regulamin DXCC wymaga potwierdzenia łączności dwustronnej, choć nie tego zdania, a ARRL we wzorze karty podaje „Mode (2-way)”. Na niskiej naklejce maleją wszystkie odstępy i czcionki, więc liczba łączności się nie zmienia. Teksty są zawsze po angielsku, bo trafiają do korespondenta. Za szeroki tekst jest zmniejszany do szerokości kolumny.

Pojemność wynika z wysokości naklejki, najwyżej 5 łączności.

Czcionka DejaVu (Sans, Sans Bold, Sans Mono) jest wbudowana. Czcionki interfejsu są systemowe i różne na każdym systemie, więc układ zależałby od komputera.

### D4. Arkusz

Arkusz to: rozmiar strony, rozmiar naklejki, liczba kolumn i wierszy, lewy i górny margines oraz krok poziomy i pionowy, w milimetrach. Avery L7160 ma stałe wartości z próby (margines 7,25 i 15,15 mm, krok 66,0 i 38,1 mm). Marginesy są wyliczone z symetrii arkusza, a operator potwierdził wszystkie wymiary wydrukiem na arkuszu naklejek.

Własny format ma stronę A4 i te same pola do wpisania. Program sprawdza, że wszystkie naklejki mieszczą się na stronie, nie nachodzą na siebie i mają co najmniej 40 × 20 mm, żeby zmieściła się jedna łączność.

Wybrany format, wymiary własnego i przesunięcie X/Y (od -20 do 20 mm) zapisuje `settings.ron`, bo zależą od drukarki i papieru, a nie od logu. Pierwsza wolna naklejka nie jest zapisywana i po otwarciu okna to zawsze pierwsza.

### D5. Druk

**macOS:** `PDFDocument` i `printOperationForPrintInfo:scalingMode:autoRotate:` ze skalą `PageScaleNone`. Okno drukowania nie ma pola skali ani zakresu stron: część stron oznaczałaby, że program nie wie, które karty wydrukowano. Operacja jest podpięta do okna „Drukuj karty QSL” przez `runOperationModalForWindow:delegate:didRunSelector:contextInfo:`, z uchwytem okna z `window::run`. Nie blokuje ona pętli zdarzeń, a wynik (wydruk albo rezygnacja) przychodzi do delegata, który wysyła komunikat do programu.

Próba z iced (`spikes/qsl-print-window`) to potwierdziła: przy otwartym oknie drukowania licznik odświeżany co 100 ms rósł bez przerwy (51 kroków w 5,4 s), a wydruk i rezygnacja dotarły do programu. Samo pokazanie okna zajmuje pętlę zdarzeń na 0,4–0,9 s. Osobny proces z oknem drukowania nie jest więc potrzebny. Operacja nie zatrzymuje delegata, więc program trzyma go do wywołania.

**Windows i Linux:** plik w katalogu tymczasowym użytkownika, otwarty w domyślnym podglądzie. Okno przypomina o papierze A4 i skali 100%. Plik ma stałą nazwę dla kopii programu, jest nadpisywany przy następnym druku i usuwany przy zamknięciu programu, bo zawiera dane łączności.

Rozważone na później: portal `org.freedesktop.portal.Print` na Linuksie i `PrintManager` na Windows. Generator się przy tym nie zmieni.

### D6. Oznaczanie jako wysłane

Po wydruku (macOS) albo otwarciu PDF (Windows, Linux) okno pokazuje pytanie z liczbą QSO. Rezygnacja w oknie drukowania na macOS go nie pokazuje. Pytanie zostaje do odpowiedzi, do następnego druku albo zamknięcia okna; bez odpowiedzi karty zostają w kolejce.

Program zapamiętuje identyfikatory QSO z wydruku. Zgoda zapisuje w jednej transakcji `qsl_sent = 'Y'` i dzisiejszą datę UTC tylko tam, gdzie stan nadal jest `Q`, więc karta zmieniona w międzyczasie zostaje bez zmian. Pola `QSL_SENT` i `QSLSDATE` znikają z pól dodatkowych tych QSO, jak przy zmianie stanu w Edycji QSO.

### D7. Menu

Menu QSL jest między Dyplomami a Oknem na wszystkich systemach. `Command::ImportConfirmations` przechodzi z `LOG_MENU` do nowej listy poleceń, bez zmiany kodu importu. Log → Serwisy zostaje na miejscu.

### D8. Dziennik

Źródło `qsl`. Wpisy tylko do Dziennika, po angielsku:

- INFO `QSL labels: sent to printer: labels=18, qsos=24, pages=1` (macOS),
- INFO `QSL labels: PDF opened: labels=18, qsos=24, pages=1` (Windows, Linux),
- INFO `QSL labels: marked as sent: qsos=24`,
- ERROR `QSL labels: printing failed: <przyczyna>`.

Rezygnacja i strona próbna dają wpis DEBUG. Wpisy nie zawierają ścieżki pliku, bo ma w sobie nazwę użytkownika.

## Risks / Trade-offs

- [Drukarka może przesuwać wydruk względem arkusza] → Przesunięcie X/Y i strona próbna. Same wymiary L7160 są potwierdzone wydrukiem.
- [Podgląd PDF na Windows i Linuksie może skalować stronę] → Przypomnienie w oknie i obrysy na stronie próbnej, które od razu pokazują zmianę skali.
- [„Wysłano do druku” nie znaczy, że papier wyszedł poprawnie] → Oznaczenie wymaga potwierdzenia operatora.
- [Bez zbiorczego dodawania kolejka jest niewygodna przy wielu kartach] → Świadomie odłożone; okno i druk się przy tym nie zmienią.
