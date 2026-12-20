# Próbki odpowiedzi callbooków

Pliki odtwarzają odpowiedzi z dokumentacji serwisów (sprawdzonej 2026-12-20), z wartościami
z przykładów w dokumentacji. Nie zawierają prawdziwych danych logowania.

- `hamqth-*.xml`: interfejs XML HamQTH w wersji 2.8 (https://www.hamqth.com/developers.php).
  Odtworzone ze struktury i przykładowych wartości dokumentacji.
- `qrz-*.xml`: interfejs XML QRZ.com w wersji 1.34 (https://www.qrz.com/XML/current_spec.html).
  `qrz-login.xml`, `qrz-search.xml` (skrócony), `qrz-not-found.xml` i `qrz-expired.xml` są
  z przykładów specyfikacji. Specyfikacja nie podaje dokładnej treści błędu złego hasła
  („password incorrect” jako przykład) ani pełnej odpowiedzi dla konta bez subskrypcji:
  `qrz-login-wrong.xml` i `qrz-search-nonsubscriber.xml` złożono z opisu (`SubExp`
  „non-subscriber”, `Message` „A subscription is required to obtain the complete data”).
