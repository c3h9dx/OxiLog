# Zadania

## 1. Wejście w tryb Contest

- [ ] 1.1 Po odczycie katalogu dopasować aktywny profil do definicji po `CONTEST_ID` i użyć istniejącej ścieżki rozpoczęcia sesji. Testy stanu obejmują jednoznaczne dopasowanie bez dialogu, brak profilu, pusty i nieznany identyfikator oraz kilka definicji z tym samym identyfikatorem.
- [ ] 1.2 Sprawdzić we wspólnym teście sesji, że po automatycznym wejściu Log filtruje po aktywnym profilu zawodów, a po powrocie do Standard aktywny pozostaje ten sam profil i wraca wcześniejszy filtr. Opisać automatyczny wybór w sekcji zawodów w README.

## 2. Ręczny wybór profilu

- [ ] 2.1 Użyć tej samej reguły dopasowania w liście profili, przy weryfikacji zapamiętanego zaznaczenia i przy zatwierdzeniu. Testy okna lub jego stanu obejmują dopasowanie, wykluczenie profili z innym lub pustym identyfikatorem, zmianę zawodów, odrzucenie nieaktualnego zaznaczenia oraz utworzenie nowego profilu, gdy lista istniejących profili jest pusta.

## Dalsze kroki

- Przy scalaniu specyfikacji uwzględnić kolejność zmian. `add-contests` wprowadza bazową specyfikację `contests`, a ta zmiana dodaje do niej reguły wyboru.
