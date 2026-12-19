# Propozycja

## Dlaczego

Aktywny Profil QSO może już zawierać identyfikator zawodów, lecz przełączenie na tryb Contest nadal otwiera okno wyboru. W tym oknie można też wybrać profil, którego identyfikator różni się od identyfikatora wybranych zawodów.

## Co się zmienia

- Przy przełączeniu na tryb Contest program użyje aktywnego Profilu QSO i od razu wybierze zawody, jeśli jego `CONTEST_ID` pasuje do jednej wczytanej definicji.
- Jeżeli dopasowanie jest niemożliwe lub niejednoznaczne, program otworzy okno „Zawody”. Po wybraniu zawodów lista istniejących profili pokaże wyłącznie profile z pasującym `CONTEST_ID`. Nadal będzie można utworzyć nowy profil.

## Możliwości

### Nowe możliwości

- `contests` — uzupełnienie specyfikacji przygotowywanej przez `add-contests` o automatyczne dopasowanie zawodów i filtrowanie profili.

### Zmieniane możliwości

## Wpływ

- Przełącznik trybu pracy i okno „Zawody” w `crates/app` korzystają z identyfikatora zapisanego w Profilu QSO i definicjach RON.
- Zależność od `add-contests`, w tym od zadania 3.3, które wprowadza `CONTEST_ID` do Profilu QSO. Tę specyfikację należy scalić z `contests` po włączeniu bazowej zmiany.
