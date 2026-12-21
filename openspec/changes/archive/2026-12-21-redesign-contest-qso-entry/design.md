# Formularz zawodów

## Kontekst

W gałęzi aktywnych zawodów w `ui.rs` każde pole z definicji dostaje osobną kontrolkę. W `app.rs` wpisana spacja w odebranej wymianie uruchamia zmianę fokusu. `contest_app.rs` już dobiera osobne listy pól dla własnej stacji i korespondenta, odczytuje `from_profile` oraz wywołuje `ContestState::next_serial`. Rdzeń waliduje pola przez `to_record` i mapuje je na dane QSO.

## Granice zmiany

Przebudowa dotyczy aktywnego formularza Contest w osobnym oknie i w ramce. Zachować WPM, Zapisz, ostrzeżenia, duplikaty, mnożniki i skróty. Wiersz przycisków F może korzystać z obecnego zawijania przy małej szerokości. Standard, format RON i schemat bazy zachowują obecne zachowanie.

## Decyzje

- Przechowywać tekst roboczy każdego kierunku, łącznie z końcowym odstępem i niepełnym wpisem. Przy wyświetlaniu podpowiedzi i odczycie składników używać uporządkowanej listy z definicji po odjęciu RST. Kolejność kluczy mapy wartości nie określa kolejności tekstu. Pojedynczy składnik tekstowy dostaje całą wartość; w grupie wieloczęściowej rozdzielać wartości odstępami, respektując walidatory. Dla tekstu zawierającego spacje dopuścić jednoznaczny podział zgodny z regułami pól; przy niejednoznaczności poprosić o korektę. Przy braku składników poza RST pominąć pole grupy i dostosować cykl Tab.
- Odróżnić automatyczną propozycję od ręcznej edycji. Zmiana znaku musi przeliczyć schemat korespondenta i usunąć nieaktualną podpowiedź. Odświeżanie widoku nie może nadpisywać edycji operatora. Brak danych profilu pozostawia składnik do uzupełnienia. Po udanym zapisie zbudować następną propozycję według stanu zawodów. Obsłużyć korektę numeru zgodnie z obecnymi regułami.
- Z tej samej interpretacji grup korzystają walidacja, zapis, podgląd mnożnika, ESM i makro `{EXCH}`. Makro zachowuje kolejność składników, w tym numer; raport pozostaje dostępny jako `{RST}`. Zapis nadal przekazuje tekst, numer oraz mapowane wartości ADIF do istniejącej ścieżki rdzenia. Dla każdego kierunku użyć wyniku `to_record`: `serial` trafia do `qso.stx` lub `qso.srx`, a `text_value()` do `qso.stx_string` lub `qso.srx_string`. Typ składnika w definicji decyduje o mapowaniu, także gdy strefa albo inna wartość tekstowa składa się z cyfr. Błąd grupy zachowuje wpis. Przy nieudanym zapisie korzystać z dotychczasowej obsługi błędów i Dziennika.
- Nadać polom drugiego wiersza stabilne identyfikatory. Przechwycić Tab tylko dla tej grupy pól i aktywnego okna, z odwrotną kolejnością dla Shift+Tab. Spacja w znaku kieruje do odebranej grupy, a jeśli zawody wymagają wyłącznie odebranego RST — do RST. Usunąć przechwytywanie spacji w tekstach grup. Standard zachowuje własną obsługę utraty fokusu. Oba przyciski Run/S&P ustawiają wskazany tryb, również po ponownym kliknięciu aktywnego.
- Dla nagłówka wykorzystać pozycje i znacznik przybliżenia z `map.rs` oraz `geo::bearing_distance`. Dla wyznaczalnego kierunku LP to (SP + 180°) modulo 360°. Pokazać odległość krótką drogą w pełnych kilometrach. Przy punktach zbieżnych lub antypodalnych pominąć nieokreślone kierunki. Po usunięciu znaku lub pozycji odświeżyć nagłówek.

## Ryzyka i sprawdzenie

Stan „grupa niepusta” nie oznacza poprawności wszystkich składników. Sprawdzić błędny numer, częściowy tekst i powtórzenie zapisu po poprawce. Oprócz rzeczywistych definicji SP DX, CQ WW i IARU użyć testowej definicji zawierającej równocześnie region i numer, aby sprawdzić pełny przebieg od wpisania grupy do zapisanego QSO.
