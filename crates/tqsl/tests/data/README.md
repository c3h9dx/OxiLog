# Dane testowe crate'u tqsl

`tqsldir/` udaje katalog danych TQSL (add-lotw-sync D7):
- `station_data` ma trzy lokalizacje: „Dom” (SP9ABC, KN09ab), „Działka” (SP9ABC/P, KO00cd) i „Bez certyfikatu” (SP9ZZZ);
- `certs/user` ma syntetyczne certyfikaty z `make-certs.sh`: wygasły i aktualny dla SP9ABC oraz aktualny dla SP9ABC/P;
- `keys/SP9ABC` zastępuje plik klucza i nie zawiera klucza. SP9ABC/P celowo nie ma pliku klucza.

Certyfikaty nie są podpisane przez ARRL, a ich klucze prywatne nie są zapisywane. Nadają się tylko do testów odczytu.
