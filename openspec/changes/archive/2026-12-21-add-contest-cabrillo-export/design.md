## Kontekst

Definicje RON zawierają warianty wymiany według DXCC i pola Rst, Serial, Text i Choice. Rdzeń przechowuje numer osobno, a składniki tekstowe łączy spacją. Sam identyfikator profilu zawodów nie określa składni zgłoszenia. Na przykład wbudowana definicja SP DX ma contest_id równy SP-DX, a WWROF wymienia identyfikator Cabrillo SPDXC. [Nagłówki Cabrillo](https://wwrof.org/cabrillo/cabrillo-v3-header/)

## Decyzje

- Rozszerzyć Definition o opcjonalną sekcję Cabrillo z identyfikatorem organizatora, deklaracjami kategorii i nagłówków, regułami zależnymi od kategorii oraz układem wiersza. Brak sekcji pozwala nadal używać zawodów do logowania. Każdy z sześciu dostarczanych wariantów ma mieć udokumentowane źródło organizatora i plik wzorcowy dla obsługiwanej edycji.
- Używać reguł sent dla stacji własnej i rcvd dla korespondenta. Formatować raport, serial oraz tekst na podstawie zapisanych wartości QSO. Cyfry w polu tekstowym mogą oznaczać strefę lub moc. Przy wielu składowych tekstowych wykorzystać definicję pól i jej walidatory. Jeśli podział wymagany przez szablon jest niejednoznaczny, wskazać łączność operatorowi.
- Przeliczać częstotliwość, kod emisji (np. PH dla SSB), szerokości i dopełnienie zgodnie z szablonem. Dodatkowe dane, np. identyfikator nadajnika wymagany dla danego QSO, muszą mieć wiarygodne źródło lub zostać uzupełnione. Dla kategorii CQ WW MULTI-ONE i MULTI-TWO organizator określa rolę ostatniej kolumny. [Format QSO WWROF](https://wwrof.org/cabrillo/cabrillo-qso-data/) · [Wzorzec CQ WW](https://www.cqww.com/cabrillo.htm)
- Dialog może wstępnie wskazać aktywny profil zawodniczy. Zwykłe pola zgłoszenia uzupełniać z dostępnych danych profilu i pozwolić uzupełnić braki dla tego eksportu. Rekordy wybierać po ID profilu. Niezgodny znak własny lub identyfikator zawodów w QSO wskazać przy walidacji. Kategoria opisuje zgłoszenie i nie służy do cichego odfiltrowania łączności.
- Udostępnić lokalny zapis .log po zbudowaniu i sprawdzeniu kompletu danych. Zapisywać plik tymczasowy w katalogu docelowym i zatwierdzać go po zakończeniu zapisu. Dane kontaktowe pozostają poza diagnostyką. Komunikaty widoczne w oknie i Dzienniku mają ten sam tekst PL/EN.

## Ryzyka i weryfikacja

Regulamin może zmieniać się między edycjami. Plik wzorcowy powinien wskazywać źródło i edycję, a test powinien porównywać cały wynik, łącznie z nagłówkiem i odstępami. Błędnej pozycji kolumny nie wykryje test porównujący wyłącznie listę słów.
