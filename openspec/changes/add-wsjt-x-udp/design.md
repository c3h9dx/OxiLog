# Projekt

## Kontekst

HLog odbiera spoty z serwerów TCP, przechowuje ich źródła i renderuje wspólną listę w Clusterze. Stan DXCC rozróżnia podmiot nowy, zaliczony i potwierdzony. Rdzeń ma parser ADIF, a ręczny zapis QSO wymaga aktywnego profilu i używa czasu bieżącego. `LoggedADIF` dostarcza wypełniony rekord z własnym czasem.

## Cele i zakres

HLog działa jako lokalny odbiornik WSJT-X. Wysyła odpowiedzi potrzebne do utrzymania sesji i wyróżnienia znaku. Zakres obejmuje dekody, podświetlenia i zapis gotowych QSO.

## Decyzje

1. **Transport i sesje.** Użyć odbiornika UDP zintegrowanego z asynchronicznym cyklem aplikacji. Nasłuch ustawić na adresie pętli zwrotnej `127.0.0.1` i konfigurowalnym porcie. Odczytywać nagłówek i typy strumienia Qt według wersji schematu. Obsłużyć wymianę `Heartbeat`, stan `Status`, wygaśnięcie sesji i `Close`. Kluczem sesji jest para adresu nadawcy i identyfikatora WSJT-X. Odpowiedzi wychodzą z tego samego gniazda do właściwego nadawcy. Obliczanie długości pól i zużycie pamięci ograniczyć do danych wiadomości. [Dokumentacja WSJT-X](https://wsjt.sourceforge.io/wsjtx-doc/wsjtx-main-2.7.0.html), [opis komunikatów w kodzie WSJT-X](https://github.com/saitohirga/WSJT-X/blob/master/Network/NetworkMessage.hpp)
2. **Dekod i częstotliwość.** Tłumaczyć nowe dekody na żywo z użyciem ostatniego `Status` danej instancji. Częstotliwość sygnału to częstotliwość radia plus przesunięcie z dekodu. Emisję odczytać z jawnego trybu dekodu lub z trybu instancji, jeśli pole dekodu używa skrótu protokołu. Czas dnia UTC przypisać do najbliższego właściwego dnia z uwzględnieniem północy. Znak nadawcy ustalać z typowych sekwencji CQ, QRZ i wiadomości adresowanych, także z kwalifikatorem CQ lub pełnym znakiem w nawiasach kątowych. Pomijać wolny tekst i nierozwiązywalne skróty znaków. W komentarzu zachować treść i SNR. Dekod o niskiej pewności może być widoczny z oznaczeniem tej cechy.
3. **Źródło i filtrowanie.** Reprezentować „WSJT-X” osobnym rodzajem źródła i zachować wspólną prezentację tabeli. Stan widoczności jest filtrem zapisanym w ustawieniach Clustera. Operacje TCP, konsola i tekstowe polecenia nadal dotyczą serwerów TCP. Użyć zasad wygaszania spotów, uwzględnić drugie źródło tego samego wiersza i nie zlewać sygnałów o różnych przesunięciach tylko dlatego, że mieszczą się w tolerancji spotu TCP.
4. **Nowy DXCC.** Użyć podstawowego klucza podmiotu dla całego otwartego logu, z gotowym zestawieniem `DxccState`. Do oceny używać wiarygodnego dekodu na żywo. Odsyłać `HighlightCallsign` dla ostatniego okresu z wersją schematu i identyfikatorem nadawcy. Ograniczyć powtórzenia tej samej odpowiedzi w jednym okresie dekodowania. Po zapisie QSO kolejne dekody korzystają z odświeżonego stanu DXCC.
5. **Zapis z UDP.** Z `LoggedADIF` wydzielić zadeklarowaną wartość ADIF i przekazać ją do wspólnego parsera. Odczytywać dokładnie jeden rekord, w tym `QSO_DATE` i `TIME_ON`, emisję z `MODE` i `SUBMODE`, raporty, pasmo i częstotliwość, lokator oraz obsługiwane pola stacji. Operator pochodzi z ADIF, jeśli go podano. W kolejce zapisu przekazać tożsamość docelowego logu i opcjonalnego aktywnego profilu z chwili przyjęcia. Przy zamknięciu lub zmianie logu zgłosić nieudany zapis, jeśli pierwotnego celu nie da się już bezpiecznie użyć. Użyć osobnego wejścia zapisu z czasem ADIF i ponownie wykorzystać walidację, repozytorium i odświeżanie widoków.
6. **Powtórzenia.** W zapisie WSJT-X sprawdzenie i wstawienie wykonać w jednej transakcji. Porównać w docelowym logu znormalizowany znak, czas rozpoczęcia zapisany w ADIF, pasmo i emisję. Takie dopasowanie obejmuje również retransmisję po ponownym uruchomieniu, a różne czasy zapisu pozwalają zachować kolejne odrębne QSO. `LoggedADIF` jest źródłem zapisu także wtedy, gdy WSJT-X dla tego QSO wysłał `QSOLogged`.

## Ryzyka i wdrożenie

- Dwa programy mogą próbować nasłuchiwać na tym samym porcie. W ustawieniach pokazać błąd otwarcia gniazda, a w dokumentacji podać sposób uzgodnienia portu i włączenia komunikatów UDP, odpowiedzi oraz nadawania zalogowanych kontaktów w formacie ADIF w WSJT-X. [Ustawienia raportowania WSJT-X](https://wsjt.sourceforge.io/wsjtx-doc/wsjtx-main-2.7.0.html#REPORTING)
- Dekod może dotrzeć przed pierwszym `Status` albo po wygaśnięciu sesji. Spot wymaga aktualnego stanu tej samej instancji, żeby nie przypisać mu częstotliwości innego odbiornika.
