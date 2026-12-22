# v0.2 roster coverage

The [embedded roster](data/cars/v0.2.json) has eight domestic and ten imported ranked model families checked on 2026-12-22. It also includes one unranked special checked on 2026-12-23. The app uses the source URLs stored in each record.

## Hyundai Avante N / Elantra N

The extra `avante-n` entry has its own game records and the label **선생님 추천**. The regular Avante keeps domestic rank 5 and its original sales total.

- Hyundai Korea's Avante N 27MY drawing (`spec_url`, page 1) labels the front and rear overhangs individually at 920 and 1,070 mm. It gives length, width and height of 4,710 × 1,825 × 1,415 mm and a 2,720 mm wheelbase.
- Hyundai Australia identifies the i30 Sedan N as the overseas Avante N / Elantra N in its announcement “Hyundai Motor turns up the heat with first images of i30 Sedan N”. Page 2 of the MY24 i30 Sedan N sheet (`radius_url`) matches all four dimensions and both tracks (1,584 and 1,579 mm) for this N sedan.
- The Australian sheet's steering table on page 1 gives an 11.7 m minimum turning **diameter**. Halving 11,700 mm gives the game's 5,850 mm radius. Hyundai labels the measurement “between kerbs / walls” without separate values. The simulator applies its usual outer-front-wheel convention.

## Missing domestic ranks

| Rank | Model | January–November sales | Reason for omission |
| ---: | --- | ---: | --- |
| 2 | Hyundai Grandeur | 73,132 | Hyundai's GN7 drawings distinguish the 5,035 and 5,050 mm bodies. No verified turning radius matched the selected generation. The 4,910 mm car's turning circle is for an older body. |
| 8 | Kia Ray | 48,571 | The May 2026 Kia catalogue shows length and wheelbase. The front/rear split and minimum turning radius could not be verified for the same body. |

Neither gap is filled with a calculator preset. No import rank was skipped. A representative shape is used for each family, including the five-seat Model Y Premium for the family that also includes Y L.

## Sales reconciliation

- The Ministry of Trade, Industry and Resources, November 2026 automotive industry trends, release 172552, figure 1 on page 4, lists domestic and imported passenger cars together. Model Y leads that table with 90,497. Removing it produces domestic positions 1–9, including Sorento 88,596, Grandeur 73,132 and Santa Fe 38,371. The domestic-only CarPrism table dated December 1 also covers Tucson at rank 10. Its 34,656 total combines Hyundai IR figures and November sales.
- The same ministry figure confirms November alone for Tucson 8,857, Avante 8,396 and Sportage 7,464. Only the cumulative values enter the game.
- Imported ranks follow the December 2 DataFact aggregation of KAIDA member registrations, January–November 2026. It groups derivatives under each family. E-Class has 22,555 and 5 Series has 21,522. QDEX's November 2026 report corroborates those totals including AMG and M5. BYD placed fourth **by brand** with 23,093. Dolphin led BYD with 9,729 cumulative registrations and ranks fifth across imported families.
- Maeil Business, article 12224840, citing CarIsYou data from the Ministry of Land, reports 22,550 E-Class, 21,103 BMW 5 Series and 90,499 Model Y. Those supplied sedan figures are independently confirmed in that series. The game keeps one KAIDA series across all ten ranks. It does not average or combine registration systems.

## How to read the vehicle dimensions

The ranks refer to the Korean market. The specifications refer to representative production bodies, including overseas versions. They are not verified Korean homologation data for every trim. For example, Avante uses the CN7 Elantra, Sportage the long-wheelbase NQ5 and GLC the X254 300d. For Seltos the source lists 1,610–1,615 mm in height, and the game uses the lower configuration. Sportage uses Kia's 1,665 mm roof-rack drawing and the 11.4 m kerb circle published for a same-wheelbase 1.6T AWD. The Santa Fe HEV drawing and turning circle likewise come from two regional Hyundai documents. Source URLs are retained separately for review.

Auto-Data, Tesla, Hyundai UK and CarExpert turning circles are diameters. The game halves them, including Model Y's 12.13 m circle. Kia Carnival and BYD already report radii. The simulator uses these as outer-front-wheel radii, an approximation when tyre-edge conventions differ. It retains the calculator's track and mirror allowances. Static neighboring bodies represent obstacle envelopes. No drawing is a guarantee of clearance.
