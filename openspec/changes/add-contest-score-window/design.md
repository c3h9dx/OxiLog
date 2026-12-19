# Projekt

## Kontekst

`ContestState` przechowuje klucze duplikatów i mnożników używane w New QSO, Clusterze i Band Mapie. Z lekkiego odczytu QSO profilu wylicza również kolejny numer. Zapytanie jest już uporządkowane według czasu QSO i identyfikatora, lecz nie pobiera efektywnego `CONTEST_ID` ani wszystkich danych potrzebnych do punktacji. Okna robocze korzystają ze wspólnego mechanizmu `WindowKind`, menu i układów.

## Cele i zakres

Podgląd obejmuje szacowanie wyniku lokalnego dla pasm i emisji aktywnej definicji. Dane wejściowe pochodzą z profilu sesji, zapisanych QSO i dostępnej listy krajów. Klasyfikacja organizatora wymaga osobnego sprawdzenia logów uczestników.

## Decyzje

1. **Punktacja w definicjach.** Dodać opcjonalną sekcję RON z uporządkowanymi regułami liczby punktów. Rdzeń wykonuje typowane warunki dotyczące kraju, kontynentu i strefy obu stacji oraz rodzaju odebranej wymiany. Pierwsza pasująca reguła przyznaje punkty. Rozróżnić prawidłowe zero od braku danych do oceny. Dotychczasowe pliki RON wczytują się z punktacją niedostępną.
2. **Odczyt i kwalifikacja.** Oprzeć odczyt podsumowania na `qso_effective` z filtrem profilu i dopasowaniem `CONTEST_ID` bez rozróżniania wielkości liter. Pobrać potrzebne dane stacji, pasma i wymiany, w tym ustawione w QSO nadpisania profilu. Stosować reguły dopuszczalności i walidatory wymiany z definicji. Przy pierwszym kwalifikującym się QSO dodać punkty i klucze mnożników, przy następnym QSO z tym samym kluczem zwiększyć licznik duplikatów. Kolejność czasu UTC i identyfikatora daje stabilny wybór.
3. **Wspólne klucze mnożników.** Wykorzystać klasyfikację z `ContestState` i zebrać punkty, QSO oraz klucze mnożników w jednym przebiegu danych podsumowania. Pokazać mnożniki liczone raz w zawodach jako wspólne, ponieważ dodawanie wierszy pasm mogłoby je powielić. Mechanizm podpowiadania następnego numeru nadal potrzebuje numerów nadanych z sesji i nie może opierać się na liczbie zaliczonych QSO.
4. **Odświeżanie i okno.** Zbudować podsumowanie przy wczytaniu sesji i po zdarzeniach wpływających na dane wyniku. Uwzględnić odpowiedzi tylko dla bieżącego logu, profilu i definicji, żeby opóźniona odpowiedź nie nadpisała nowej sesji. Dodać okno robocze do `WindowKind`, menu natywnego i menu aplikacji. Widok przedstawia podsumowanie w nagłówku, tabelę pasm oraz rozwijaną listę mnożników.

## Przypadki punktacji do odwzorowania

- CQ WW CW i SSB. Odróżnić własny kraj, inny kraj tego samego kontynentu, wyjątek północnoamerykański i różne kontynenty. Sprawdzić również mnożnik za łączność za zero punktów, zbiór WAE i IG9/IH9 oraz ograniczenie mnożnika dla stacji morskich. [Regulamin CQ WW, sekcja IV](https://cqww.com/rules.htm)
- ARRL DX CW i SSB. Zaliczone QSO jest warte 3 punkty. Mnożniki zależą od strony W/VE lub DX i są rozliczane na paśmie. Sprawdzić wyjątki krajowe z definicji. [Regulamin ARRL DX](https://contests.arrl.org/ContestRules/DX-Rules.pdf)
- SP DX. Dla stacji polskiej punkty zależą od kontynentu korespondenta spoza Polski. Dla stacji zagranicznej kwalifikują się QSO z Polską za 3 punkty. Sprawdzić obie strony i mnożniki na paśmie niezależnie od emisji. [Regulamin SP DX, punkty 8–10](https://spdxcontest.pzk.org.pl/2026/rules.php)
- IARU HF. HQ i kody funkcyjne dają po 1 punkcie i własny rodzaj mnożnika. Dla stacji wysyłających strefę ITU odróżnić tę samą strefę, inną strefę na tym samym kontynencie i różne strefy na różnych kontynentach. Wykorzystać zapisaną wymianę. [Regulamin IARU HF, sekcja 5](https://contests.arrl.org/ContestRules/IARU-HF-Rules.pdf)

## Ryzyka i wdrożenie

- Brak klasyfikacji lub odebranej wymiany może uniemożliwić ocenę QSO. Zachować rozróżnienie między łącznością odrzuconą, duplikatem i łącznością z brakującymi danymi oraz oznaczyć niepełny wynik.
- Pliki z lokalnego katalogu są czytane przez HLog. Żeby włączyć punktację w istniejącej instalacji, użytkownik kopiuje nowsze definicje lub uzupełnia swoje pliki o sekcję punktacji. Rozszerzenie wykorzystuje istniejące pola bazy.
