# Przygotowanie ikon platformowych

## Kontekst

Pakowanie macOS i kod Docka korzystają z `assets/icon.icns`. Okna iced używają `assets/icon-256.png`, a skrypt budowania na Windows osadza `assets/icon.ico`. Oba pliki pochodne tworzy `assets/make-icons.sh`.

## Cel

Dostarczyć jeden wzór we wszystkich trzech formatach, zachowując istniejące ścieżki zasobów.

## Decyzja

Przy wdrożeniu skopiować wskazany ICNS bajt w bajt do `assets/icon.icns`, a następnie uruchomić istniejący generator. Jego wejście zawiera m.in. reprezentacje 16, 32, 64 i 256 px. Wariant 48 px powstaje z obrazu 64 px. README ma wskazywać źródło oraz kolejność kopiowania i generowania. Dzięki temu wymagania bazowej zmiany `add-app-icon` dotyczące ścieżki `assets/icon.icns` pozostają spełnione.

## Ryzyka i weryfikacja

Stary obraz o poprawnych wymiarach może przejść obecne testy formatu. Porównać ICNS przez `cmp`, a piksele wariantu PNG i obrazów w ICO z odpowiednimi rozmiarami wyprowadzonymi z wybranego źródła. Do sprawdzenia pakietu użyć świeżo zbudowanego wydania.
