# Design

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- `qsl_labels.rs` dzieli karty na naklejki stałą pojemnością arkusza (`Sheet::capacity`, `labels(groups, capacity)`). `qsl_pdf.rs` układa naklejkę jako listę tekstów (`layout`) i rysuje ją w PDF. Okno (`qsl_print_view.rs`) ma listę grup z polami wyboru i rysunek arkusza.
- Próba `spikes/qsl-qr` tworzy naklejkę z kodem QR w PDF; biblioteka do kodów QR odczytuje go z obrazu strony. Nie ma w niej jeszcze formatu QSL_QR_Label, a kodów nie skanowano z papieru (stan sprzed zadań 1.1 i 1.2).
- Oficjalnej specyfikacji kodu DARC nie udało się znaleźć. Format pochodzi z kodu programu QSL_QR_Label, którego autor deklaruje zgodność z tą specyfikacją i podaje, że takie karty stosuje się na razie tylko w Niemczech i oddaje do biura osobno.
- Karta z kodami DARC, którą odczytano w czasie analizy, ma w kodzie emisję PSK31, czyli tę samą nazwę co w tabeli karty, i korekcję błędów L.

## Goals / Non-Goals

**Goals:**

- Podgląd i PDF z jednego układu, więc podgląd nie może pokazać czegoś innego niż wydruk.
- Liczba naklejek w oknie, na rysunku arkusza, w podglądzie i w PDF z jednego podziału.

**Non-Goals:**

- Wspólny mechanizm dla wielu formatów kodu. Następny format doda go wtedy, gdy będzie potrzebny.

## Decisions

### D1. Przełącznik

`LabelSettings.qr: bool`, domyślnie `false`, zapisywany w `settings.ron` razem z arkuszem. W oknie to `toggler` z iced w wierszu pola „Droga”, z podpisem „Kod QR”.

### D2. Tekst kodu

Osobna czysta funkcja z naklejki do tekstu, z wierszami rozdzielonymi `\n` i bez znaku końca na ostatnim, tak jak w QSL_QR_Label. Znaki i manager są takie jak na naklejce, czyli wielkimi literami.

QSL_QR_Label bierze emisję z pola ADIF `MODE`, czyli np. SSB zamiast USB. Kod ma tę samą emisję co tabela naklejki: tak jest na karcie DARC, a kod i tekst jednej karty nie mogą się różnić. Wartość `-|-` (nieznany stan karty) nie występuje, bo OxiLog zna tylko kartę otrzymaną i nieotrzymaną.

### D3. Rozmiar kodu i pojemność

Kod ma korekcję L, jak na karcie DARC, i moduł 0,4 mm. Gdy się nie mieści, moduł maleje najwyżej do 0,35 mm. Kod z marginesem 4 modułów zajmuje najwyżej 45% szerokości i całą wysokość naklejki.

Naklejka z kodem ma najwyżej 3 łączności. Na L7160 kod trzech łączności ma ok. 26 mm, a przy pięciu ok. 29 mm i czcionka tabeli spadłaby poniżej 5 pt. Ten sam limit ma generator kart DA6IC, który używa tego formatu.

Próba na papierze (1.2): telefon wykrył wszystkie 6 kodów, z modułem 0,4 i 0,35 mm, więc moduł i limit zostają. Telefon pokazał tylko „brak używalnych danych”, bo kod to zwykły tekst; treść z obrazu tej samej strony odczytał poprawnie dekoder Apple. Na papierze treść sprawdza zadanie 4.2.

Rozmiar kodu zależy od długości znaków, więc pojemność nie jest stała dla arkusza. Podział bierze kolejne łączności grupy, dopóki kod się mieści. Podział dostaje cały `LabelSettings` zamiast samej pojemności, a naklejka niesie gotowy kod albo informację, że się nie zmieścił. Bez kodu QR podział działa jak dotąd.

Rozważone: blokada druku, gdy kod się nie mieści. Odrzucona: jeden nietypowy manager zatrzymałby cały arkusz, a naklejka bez kodu nadal jest poprawna.

### D4. Układ naklejki z kodem

Kod jest po prawej, w środku wysokości, a wszystkie teksty w węższym polu po lewej. Manager przechodzi do osobnej linii pod znakiem, bo obok nie ma miejsca. „Confirming our 2-way QSO” jest nad tabelą, a „PSE QSL” albo „TNX QSL” nad znakiem stacji. Bez kodu układ się nie zmienia.

Operator uznał czcionkę tabeli z próby (5,7 pt przy 3 łącznościach) za trochę za małą. Kolumny mają więc szerokość z danych i węższe odstępy, a nagłówek zmniejsza się do kolumny, co daje ok. 6,4 pt przy tym samym kodzie. Na niskiej naklejce maleją odstępy linii i pozostałe teksty, a liczba łączności zależy także od wysokości.

Ciemne moduły sąsiadujące w wierszu są jednym prostokątem, żeby wygładzanie nie zostawiało szpar.

### D5. Podgląd

`layout` zwraca teksty i prostokąty kodu, a rysują je dwa miejsca: PDF i `canvas` w oknie. Podgląd ma proporcje naklejki, białe tło w każdym motywie i skalę dopasowaną do miejsca. Te same pliki DejaVu są wczytywane do iced przy starcie, żeby tekst miał te same szerokości.

Podgląd jest na samej górze prawej kolumny, nad wyborem arkusza, żeby nie zabierał miejsca liście kart. Ma stałą wysokość ok. 150 punktów, także gdy nie ma czego pokazać, więc pola pod nim nie przeskakują. Rysunek arkusza dostaje resztę. Okno rośnie: domyślnie do ok. 1020 × 760, a najmniejsze do ok. 960 × 680. Wtedy przy własnym formacie, przypomnieniu o skali i pytaniu o oznaczenie rysunek arkusza ma jeszcze ok. 160 punktów wysokości i naklejki da się klikać.

Zaznaczenie to klucz grupy w stanie okna, niezależny od pola wyboru do druku. Gdy klucza nie ma na widocznej liście, obowiązuje pierwsza pozycja. Przy kilku naklejkach po prawej stronie podglądu są przyciski poprzedniej i następnej oraz „Naklejka 1 z 2”. Zmiana pozycji wraca do pierwszej naklejki.

Rozważone: podgląd pod listą kart. Odrzucony, bo skracałby listę.

Rozważone: obraz z PDF. Odrzucone, bo wymaga pakietu do rysowania PDF.

### D6. Dziennik

Wpisy o druku zostają bez zmian. Dochodzi tylko WARN o naklejkach bez kodu, dodawany razem z wpisem o udanym druku. Strona próbna nie ma kodów i go nie daje.

## Risks / Trade-offs

- [Drobny kod może się nie zeskanować z papieru] → Wydruk i skan próby przed wdrożeniem układu; zmiana modułu albo limitu łączności trafia do specyfikacji przed dalszą pracą.
- [Biuro może nie obsługiwać kodów albo wymagać osobnego oddawania kart] → Funkcja domyślnie wyłączona, a `README.md` podaje to ograniczenie.
- [Format może różnić się od dzisiejszej specyfikacji DARC] → Tekst powstaje w jednej funkcji i łatwo go poprawić.
- [Mniej łączności na naklejce to więcej naklejek] → Okno od razu podaje nową liczbę naklejek i stron.
- [Kod zmniejsza czcionkę tabeli] → Limit 3 łączności i próbny wydruk; bez kodu naklejka zostaje bez zmian.
