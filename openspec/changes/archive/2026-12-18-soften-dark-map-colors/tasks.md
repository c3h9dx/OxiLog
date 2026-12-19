# Tasks

## 1. Odświeżanie podkładu

- [x] 1.1 Powiązać ważność pamięci podręcznej mapy z kolorami użytymi do narysowania wody, lądu i granic. Dodać test regresji dla sekwencji jasny → ciemny → jasny przy stałym rozmiarze oraz powtórnego odrysowania z tą samą paletą. Uruchomić `cargo test -p hlog-app`.

## 2. Sprawdzenie w aplikacji

- [x] 2.1 W ramce i w osobnym oknie przełączyć motyw w obu kierunkach przy otwartej Mapie, bez zmieniania jej rozmiaru. Za każdym razem porównać kolory podkładu i widocznych nakładek z kolorami po uruchomieniu aplikacji w motywie docelowym.

Weryfikacja 2.1: porównanie obrazów z renderera Iced (Tiny Skia) dla widoku ramki i osobnego okna, przy stałym rozmiarze i czasie UTC. W obu kierunkach obraz po przełączeniu był identyczny z pierwszym renderem w motywie docelowym.
