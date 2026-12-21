# Próbki odpowiedzi LoTW (add-lotw-sync, zadanie 1.4)

| Plik | Źródło |
|---|---|
| `bad-login.html` | Prawdziwa odpowiedź `lotwreport.adi` dla nieistniejącego konta, pobrana 2026-12-21. HTTP 200, `text/html`, formularz logowania i tekst `Username/password incorrect`, bez `<eoh>`. Adres IP klienta zamieniony na 192.0.2.1. |
| `upload-rejected.html` | Prawdziwa odpowiedź `POST /lotw/upload` (pole `upfile`) na niepodpisany plik tekstowy, wysłana 2026-12-21. Znaczniki `<!-- .UPL. rejected -->` i `<!-- .UPLMESSAGE. File does not appear to be a TrustedQSL file -->`. Adres IP zamieniony na 192.0.2.1. |
| `upload-accepted.html` | Syntetyczna: `upload-rejected.html` ze znacznikami zmienionymi na `accepted` i przykładowy komunikat. Do zastąpienia prawdziwą odpowiedzią przy zadaniu 7.3. |
| `report-confirmations.adi` | Syntetyczny raport zbudowany według dokumentacji `lotwreport.adi` (nagłówek z `APP_LoTW_LASTQSL` i `APP_LoTW_NUMREC`, `<eoh>`, rekord z `qso_qsldetail` i `qso_withown`, `APP_LoTW_EOF`). Do zastąpienia zanonimizowanym prawdziwym raportem przy zadaniu 7.3. |
