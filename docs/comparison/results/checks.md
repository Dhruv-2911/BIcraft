# What was checked by hand after the run

Seed 935102, 10 million rows, the data of the run.

## A sum of rounded products: `freight` 28

`SUMX('Frachten', 'Frachten'[Charge] * 'Frachten'[Weight])` by owner; a fixed decimal by a decimal number, each product rounded to four decimals. The first owner, 1,468,375 rows:

| | Sum |
|---|---:|
| BIcraft | 422.1818 |
| DataFusion | 422.1816 |
| DuckDB | 422.1748 |
| Polars | 422.1549 |
| Exact arithmetic on the numbers as the computer holds them, halves away from zero or to the even digit | 422.1785 |
| Exact arithmetic on the numbers as they are written, halves away from zero | 422.1841 |
| The same, halves to the even digit | 422.1530 |

Many products fall on a half of the fourth decimal. What Power BI Desktop answers was not asked: it is not on this machine.

## A ranking: `meters` 27

72 months ranked by a sum of decimal numbers. The month 202202 has 372.5 in BIcraft and rank 41; 372.4999999999999 in the three others and rank 42.

## Two questions whose process ended: `freight` N17 and `stock` N13

DataFusion, a condition on the year *or* on another table. In the run the system ended the process. `stock` N13 was asked again of DataFusion alone, with the text of the run (a build ran beside it): not answered after 40 seconds,
3.2 GB until then and rising past 7 GB, where we stopped it. The other text the run tried ended too. It counts 30 seconds.

## The licences

The licence files of the installed packages (DuckDB 2.0.1 and Polars 2.2.0: MIT; DataFusion 56.0.0: Apache 2.0) were searched for "benchmark": the word is in none.

## One order's rows, 0.16.0 and 0.16.1: `freight` N10 and N11

BIcraft alone, 4 threads, 10 million rows, the data ready, the caches of answers emptied before each question; a build ran beside it, so the times are rough. Milliseconds, in the order asked. N10 is a chart filtered on one order, N11 the list of its rows.

| | N11 | N11 | N11 | N11 | N10 | N10 | N10 | N11 | N11 | N11 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0.16.0 | 354.0 | 79.7 | 80.6 | 79.6 | 358.6 | 5.7 | 4.3 | 2.6 | 2.4 | 2.6 |
| 0.16.1 | 85.7 | 82.5 | 80.6 | 80.2 | 47.5 | 5.0 | 4.4 | 83.5 | 80.3 | 79.8 |
