# Tables of a run

Machine: Intel(R) Xeon(R) Processor @ 2.30GHz, 13 GB. Versions: python 3.13.18, duckdb 2.0.1, polars 2.2.0, datafusion 56.0.0, pyarrow 27.0.0, bicraft-cli 0.16.1.

## A report of one page, opened, clicked, loaded again, 4 threads

Seconds, the median and, between brackets, the least and the most. DuckDB has two files, its own and Parquet: the faster in the middle counts, and is named. Answered: the figures of the eight visuals are ready; nobody draws them here.

### flights: eight visuals, the slicer is the month

| Moment | BIcraft | DuckDB | Polars | DataFusion |
|---|---:|---:|---:|---:|
| file opened from the disk, page answered | 0.063 (0.060 to 0.065) | 0.047 (0.045 to 0.068) own file | 0.046 (0.033 to 0.057) | 0.105 (0.096 to 0.108) |
| then click 1, July | 0.011 (0.011 to 0.011) | 0.016 (0.015 to 0.021) own file | 0.019 (0.016 to 0.019) | 0.031 (0.028 to 0.035) |
| then click 2, January | 0.007 (0.006 to 0.007) | 0.016 (0.015 to 0.023) own file | 0.017 (0.016 to 0.018) | 0.027 (0.026 to 0.030) |
| then click 3, December | 0.007 (0.006 to 0.008) | 0.016 (0.015 to 0.021) own file | 0.018 (0.015 to 0.019) | 0.028 (0.024 to 0.030) |
| data loaded again (every column) | 0.036 (0.031 to 0.038) | 0.101 (0.099 to 0.102) | 0.060 (0.051 to 0.062) | 0.046 (0.043 to 0.050) |
| data loaded again, page answered | 0.054 (0.051 to 0.063) | 0.133 (0.131 to 0.136) | 0.093 (0.080 to 0.094) | 0.102 (0.094 to 0.105) |
| then click 1, July | 0.011 (0.010 to 0.013) | 0.019 (0.018 to 0.019) | 0.015 (0.014 to 0.016) | 0.024 (0.022 to 0.026) |
| then click 2, January | 0.008 (0.007 to 0.009) | 0.017 (0.016 to 0.024) | 0.015 (0.012 to 0.016) | 0.022 (0.021 to 0.023) |
| then click 3, December | 0.008 (0.007 to 0.008) | 0.018 (0.017 to 0.025) | 0.014 (0.014 to 0.015) | 0.022 (0.020 to 0.026) |
| asked again and again: the page without a click | 0.009 (0.008 to 0.011) | 0.030 (0.028 to 0.036) | 0.027 (0.023 to 0.027) | 0.048 (0.044 to 0.051) |
| asked again and again: click on July | 0.007 (0.006 to 0.010) | 0.019 (0.017 to 0.021) | 0.013 (0.012 to 0.014) | 0.022 (0.022 to 0.025) |
| asked again and again: click on January | 0.007 (0.006 to 0.008) | 0.017 (0.016 to 0.020) | 0.013 (0.012 to 0.015) | 0.020 (0.019 to 0.024) |
| asked again and again: click on December | 0.007 (0.006 to 0.010) | 0.018 (0.017 to 0.021) | 0.013 (0.012 to 0.016) | 0.020 (0.019 to 0.023) |
| file on the disk | 8 MB | 11 MB own, 7 MB Parquet | 7 MB | 7 MB |
| most memory, file opened and clicked | 0.09 GB | 0.10 GB | 0.15 GB | 0.21 GB |
| most memory, data loaded and clicked | 0.12 GB | 0.15 GB | 0.18 GB | 0.24 GB |

Visuals: Cards: flights, cancelled, average delay at departure; Bars: flights by airline; Line: flights and average delay on arrival, day by day; Matrix with its totals: flights by airline and airport of departure; Bars: the 10 destinations with the most flights; Columns: flights and cancelled by hour of the day; Table: by airport of departure, planes used, miles flown, share of flights more than 15 minutes late; List: the 100 longest delays.

How each answered the page and each click in memory, its fastest way: DuckDB: each, each, each, each; Polars: each, kept together, kept together, kept together; DataFusion: each, kept, kept, kept.

Refused, ended or unlike BIcraft's: none.

### scenes: eight visuals, the slicer is the year

| Moment | BIcraft | DuckDB | Polars | DataFusion |
|---|---:|---:|---:|---:|
| file opened from the disk, page answered | 0.364 (0.354 to 0.384) | 0.436 (0.418 to 0.457) own file | 0.583 (0.547 to 0.666) | 1.042 (0.929 to 1.076) |
| then click 1, 2020 | 0.149 (0.141 to 0.162) | 0.106 (0.105 to 0.117) own file | 0.205 (0.201 to 0.214) | 0.310 (0.300 to 0.343) |
| then click 2, 2014 | 0.034 (0.033 to 0.045) | 0.102 (0.100 to 0.111) own file | 0.205 (0.186 to 0.229) | 0.320 (0.299 to 0.372) |
| then click 3, 2001 | 0.029 (0.028 to 0.031) | 0.088 (0.086 to 0.093) own file | 0.184 (0.168 to 0.198) | 0.308 (0.285 to 0.326) |
| data loaded again (every column) | 0.796 (0.736 to 0.819) | 1.816 (1.745 to 1.858) | 1.109 (1.052 to 1.295) | 1.115 (1.074 to 1.205) |
| data loaded again, page answered | 1.000 (0.939 to 1.063) | 2.199 (2.095 to 2.260) | 1.375 (1.327 to 1.651) | 1.552 (1.514 to 1.767) |
| then click 1, 2020 | 0.295 (0.283 to 0.311) | 0.107 (0.106 to 0.154) | 0.063 (0.056 to 0.074) | 0.077 (0.075 to 0.081) |
| then click 2, 2014 | 0.172 (0.163 to 0.183) | 0.107 (0.105 to 0.128) | 0.049 (0.047 to 0.073) | 0.074 (0.071 to 0.080) |
| then click 3, 2001 | 0.084 (0.083 to 0.086) | 0.091 (0.088 to 0.102) | 0.050 (0.041 to 0.059) | 0.054 (0.052 to 0.059) |
| asked again and again: the page without a click | 0.048 (0.045 to 0.072) | 0.362 (0.335 to 0.408) | 0.273 (0.248 to 0.286) | 0.497 (0.409 to 0.576) |
| asked again and again: click on 2020 | 0.034 (0.032 to 0.040) | 0.114 (0.107 to 0.121) | 0.056 (0.053 to 0.070) | 0.074 (0.071 to 0.086) |
| asked again and again: click on 2014 | 0.033 (0.032 to 0.037) | 0.107 (0.102 to 0.115) | 0.050 (0.046 to 0.059) | 0.074 (0.071 to 0.086) |
| asked again and again: click on 2001 | 0.030 (0.028 to 0.033) | 0.094 (0.088 to 0.115) | 0.045 (0.043 to 0.052) | 0.055 (0.050 to 0.065) |
| file on the disk | 1552 MB | 834 MB own, 1093 MB Parquet | 1093 MB | 1093 MB |
| most memory, file opened and clicked | 0.58 GB | 0.85 GB | 1.05 GB | 1.92 GB |
| most memory, data loaded and clicked | 2.63 GB | 4.52 GB | 3.59 GB | 4.15 GB |

Visuals: Cards: photographs, their size, places seen; Line: photographs month by month; Columns: photographs by month of the year and satellite; Matrix with its totals: size by satellite and category of quality; Bars: the 10 places photographed the most; Table: by camera, photographs, places seen, average cloud where it was measured; Columns: share of the photographs with less than 10 % of cloud, by month of the year; List: the 100 largest photographs.

How each answered the page and each click in memory, its fastest way: DuckDB: each, kept, kept, kept; Polars: each, together, together, together; DataFusion: each, kept, kept, kept.

Refused, ended or unlike BIcraft's: none.

### weather: eight visuals, the slicer is the country

| Moment | BIcraft | DuckDB | Polars | DataFusion |
|---|---:|---:|---:|---:|
| file opened from the disk, page answered | 0.545 (0.539 to 0.620) | 1.352 (1.318 to 1.517), Parquet | 1.390 (1.359 to 1.578) | 3.094 (2.960 to 3.198) |
| then click 1, Canada | 0.116 (0.115 to 0.133) | 0.286 (0.283 to 0.372), Parquet | 0.247 (0.224 to 0.284) | 0.439 (0.421 to 0.506) |
| then click 2, Australia | 0.104 (0.099 to 0.113) | 0.408 (0.397 to 0.474), Parquet | 0.312 (0.292 to 0.322) | 0.601 (0.582 to 0.666) |
| then click 3, United States | 0.239 (0.238 to 0.264) | 1.780 (1.770 to 1.930), Parquet | 1.169 (1.160 to 1.246) | 2.373 (2.324 to 2.560) |
| data loaded again (every column) | 0.281 (0.272 to 0.299) | 1.488 (1.477 to 1.538) | 1.319 (1.286 to 1.373) | 0.671 (0.634 to 0.706) |
| data loaded again, page answered | 0.677 (0.643 to 0.722) | 3.386 (3.377 to 3.553) | 2.188 (2.143 to 2.236) | 2.849 (2.809 to 2.898) |
| then click 1, Canada | 0.160 (0.154 to 0.171) | 0.326 (0.321 to 0.371) | 0.148 (0.134 to 0.152) | 0.469 (0.461 to 0.489) |
| then click 2, Australia | 0.106 (0.104 to 0.108) | 0.401 (0.386 to 0.413) | 0.207 (0.201 to 0.214) | 0.601 (0.570 to 0.613) |
| then click 3, United States | 0.235 (0.233 to 0.237) | 1.936 (1.903 to 1.970) | 0.687 (0.660 to 0.706) | 1.695 (1.646 to 1.778) |
| asked again and again: the page without a click | 0.174 (0.171 to 0.193) | 1.866 (1.831 to 1.909) | 0.838 (0.799 to 0.855) | 2.166 (2.078 to 2.279) |
| asked again and again: click on Canada | 0.103 (0.099 to 0.109) | 0.336 (0.321 to 0.347) | 0.137 (0.128 to 0.158) | 0.486 (0.471 to 0.511) |
| asked again and again: click on Australia | 0.099 (0.098 to 0.108) | 0.401 (0.387 to 0.415) | 0.203 (0.192 to 0.216) | 0.589 (0.565 to 0.641) |
| asked again and again: click on United States | 0.228 (0.226 to 0.252) | 1.901 (1.864 to 1.938) | 0.656 (0.625 to 0.686) | 1.638 (1.581 to 1.767) |
| file on the disk | 90 MB | 351 MB own, 164 MB Parquet | 164 MB | 164 MB |
| most memory, file opened and clicked | 0.44 GB | 1.69 GB | 2.40 GB | 4.64 GB |
| most memory, data loaded and clicked | 0.84 GB | 3.23 GB | 5.81 GB | 5.40 GB |

Visuals: Cards: readings, stations, days; Line: average highest temperature month by month; Bars: readings by what is measured; Matrix with its totals: readings by what is measured and quarter; Bars: the 20 stations with the most rain; Table: by code of measure, readings, lowest, highest, average; Line: stations that wrote each day; List: the 100 hottest readings that passed the checks.

How each answered the page and each click in memory, its fastest way: DuckDB: each, kept, kept, kept; Polars: together, kept together, kept together, kept together; DataFusion: each, kept, kept, kept.

Refused, ended or unlike BIcraft's: none.

## 4 threads

Seconds, added up over the lines.

| What | Rows | Lines | BIcraft | DuckDB | Polars | DataFusion | The fastest other of each line | First | Level | Behind |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| loading | 10 M | 17 | 6.27 | 17.7 | 8.66 | 7.27 | 6.71 | 7 | 7 | 3 |
| loading | real | 3 | 1.05 | 3.31 | 2.38 | 1.72 | 1.72 | 2 | 1 | 0 |
| questions | 10 M | 679 | 11.7 | 50.9 | 60.8 | 349.0 (7 at 30 s) | 43.6 | 644 | 13 | 22 |
| questions | real | 85 | 1.31 | 9.22 | 4.66 | 8.63 | 4.28 | 79 | 1 | 5 |
| lists of rows | 10 M | 58 | 1.12 | 1.97 | 1.57 | 4.29 | 1.34 | 42 | 0 | 16 |
| lists of rows | real | 5 | 0.02 | 0.13 | 0.07 | 0.23 | 0.04 | 4 | 1 | 0 |
| loading every column | 10 M | 16 | 2.78 | 6.99 | 4.23 | 4.18 | 3.49 | 11 | 3 | 2 |
| loading every column | real | 3 | 1.02 | 3.30 | 2.40 | 1.79 | 1.79 | 3 | 0 | 0 |
| first runs | 10 M | 737 | 16.8 | 54.5 | 66.2 | 355.5 (7 at 30 s) | 46.4 | 668 | 15 | 54 |
| first runs | real | 90 | 1.58 | 9.44 | 4.98 | 9.05 | 4.54 | 80 | 2 | 8 |
| a file opened cold, to the first answer | 10 M | 51 | 6.09 | 3.68 | 4.23 | 5.01 | 3.46 | 3 | 2 | 46 |
| a file opened cold, to the first answer | real | 9 | 1.31 | 0.61 | 0.81 | 0.88 | 0.60 | 2 | 0 | 7 |
| then a question on other columns | 10 M | 51 | 4.01 | 2.79 | 3.60 | 4.61 | 2.69 | 9 | 7 | 35 |
| then a question on other columns | real | 9 | 0.72 | 0.31 | 0.44 | 0.68 | 0.31 | 0 | 0 | 9 |
| the first question again | 10 M | 51 | 0.23 | 1.45 | 2.93 | 3.40 | 1.45 | 51 | 0 | 0 |
| the first question again | real | 9 | 0.03 | 0.35 | 0.59 | 0.65 | 0.33 | 9 | 0 | 0 |
| loading (composed) | 1 M | 17 | 1.21 | 3.02 | 1.46 | 1.89 | 1.45 | 10 | 1 | 6 |
| composed, a column of the query | 1 M | 147 | 1.51 | 2.07 | 2.51 | 4.29 | 1.86 | 84 | 13 | 50 |
| composed, the others | 1 M | 193 | 0.86 | 2.10 | 2.54 | 5.24 | 1.89 | 167 | 14 | 12 |
| **loading, questions and lists** | 10 M | 754 | 19.1 | 70.6 | 71.1 | 360.5 (7 at 30 s) | 51.7 | 693 | 20 | 41 |
| **loading, questions and lists** | real | 93 | 2.38 | 12.7 | 7.12 | 10.6 | 6.04 | 85 | 3 | 5 |
| a file opened cold, to the first answer, both | together | 60 | 7.40 | 4.29 | 5.04 | 5.89 | 4.05 | 5 | 2 | 53 |
| then a question on other columns, both | together | 60 | 4.73 | 3.11 | 4.04 | 5.29 | 3.00 | 9 | 7 | 44 |
| the first question again, both | together | 60 | 0.26 | 1.79 | 3.52 | 4.05 | 1.78 | 60 | 0 | 0 |
| **the same, both** | together | 847 | 21.5 | 83.3 | 78.2 | 371.1 (7 at 30 s) | 57.7 | 778 | 23 | 46 |
| the same without the lines that somebody did not finish | together | 840 | 20.8 | 80.1 | 75.1 | 161.1 | 55.0 | 771 | 23 | 46 |

| Most memory a process held, GB | Rows | BIcraft | DuckDB | Polars | DataFusion |
|---|---:|---:|---:|---:|---:|
| loading, then answering | 10 M | 3.21 (wide) | 6.75 (wide) | 10.41 (wide) | 9.95 (wide) |
| loading every column | 10 M | 2.35 | 2.24 | 2.60 | 3.50 |
| loading, then answering | real | 2.67 (scenes) | 3.78 (scenes) | 4.92 (weather) | 5.01 (scenes) |
| loading every column | real | 2.72 | 4.16 | 5.78 | 4.15 |

Questions and lists of rows: on the line in the middle, the fastest other takes 3.10 times BIcraft's time.

32 of these questions BIcraft answers from what its import made, without reading a row (counts, totals): BIcraft 0.03 s, DuckDB 1.77 s, Polars 1.94 s, DataFusion 2.24 s. They are in the totals above.

### Where BIcraft is behind, 4 threads: 275 lines, the most time lost first

| Where | What | Asked | BIcraft, ms | DuckDB, ms | Polars, ms | DataFusion, ms | Times |
|---|---|---|---:|---:|---:|---:|---:|
| members, 10 M | first runs | members N01: by the first letters of a text | 535 | 128 | 163 | 224 | 4.18 |
| freight, 10 M | first runs | freight N02: by a piece between two marks | 514 | 256 | 248 | 117 | 4.38 |
| tasks, 10 M | first runs | tasks N01: by the first letters of a text | 426 | 99.4 | 59.0 | 83.2 | 7.22 |
| members, 10 M | questions | members N01: by the first letters of a text | 474 | 135 | 151 | 192 | 3.51 |
| weather, real | a file opened cold, to the first answer | weather 05: Four slicers together: temperatures of the third quarter of 1949 by American state | 380 | 54.1 | 64.9 | 100 | 7.03 |
| captures, 10 M | first runs | captures N02: by the first letters of a text | 368 | 91.0 | 44.2 | 43.6 | 8.45 |
| weather, real | a file opened cold, to the first answer | weather 20: Detail rows: the 100 deepest snows of February 1949 | 340 | 29.3 | 25.7 | 69.5 | 13.22 |
| events, 10 M | first runs | events N08: one identifier, added up | 266 | 2.9 | 10.3 | 29.1 | 91.81 |
| zones, 10 M | first runs | zones N06: one identifier, its rows | 351 | 97.7 | 101 | 284 | 3.59 |
| claims, 10 M | loading | loading: the columns the questions name, to the first answer | 778 | 795 | 1030 | 534 | 1.46 |
| zones, 10 M | lists of rows | zones N06: one identifier, its rows | 336 | 98.5 | 95.4 | 289 | 3.52 |
| captures, 10 M | a file opened cold, to the first answer | captures O3: largest rows | 451 | 257 | 233 | 229 | 1.97 |
| captures, 10 M | then a question on other columns | captures O2: list slicer | 402 | 233 | 294 | 194 | 2.07 |
| members, 10 M | loading | loading: the columns the questions name, to the first answer | 569 | 658 | 367 | 486 | 1.55 |
| tasks, 10 M | a file opened cold, to the first answer | tasks O3: largest rows | 267 | 133 | 126 | 80.1 | 3.34 |
| weather, real | then a question on other columns | weather 01: Cards: readings, stations, days | 218 | 36.3 | 42.3 | 87.0 | 6.00 |
| events, 10 M | a file opened cold, to the first answer | events O3: largest rows | 300 | 135 | 127 | 172 | 2.36 |
| wide, 10 M | a file opened cold, to the first answer | wide O2: list slicer | 249 | 82.2 | 100 | 224 | 3.03 |
| sensors, 10 M | first runs | sensors N03: by the hour of a moment | 186 | 20.8 | 75.6 | 43.2 | 8.97 |
| events, 10 M | then a question on other columns | events O2: list slicer | 252 | 103 | 132 | 160 | 2.44 |
| wide, 10 M | then a question on other columns | wide O3: largest rows | 183 | 43.8 | 47.5 | 141 | 4.19 |
| tasks, 10 M | then a question on other columns | tasks O2: list slicer | 213 | 100 | 112 | 80.1 | 2.66 |
| wide, 10 M | then a question on other columns | wide O1: card: sum, average, rows | 190 | 58.2 | 57.3 | 159 | 3.32 |
| captures, 10 M | questions | captures N02: by the first letters of a text | 173 | 91.9 | 41.6 | 42.9 | 4.17 |
| tasks, 10 M | questions | tasks N01: by the first letters of a text | 178 | 101 | 47.0 | 66.8 | 3.79 |
| sensors, 10 M | then a question on other columns | sensors O2: list slicer | 181 | 53.4 | 114 | 74.8 | 3.39 |
| captures, 10 M | a file opened cold, to the first answer | captures O1: card: sum, average, rows | 177 | 53.4 | 63.6 | 74.1 | 3.31 |
| sensors, 10 M | a file opened cold, to the first answer | sensors O3: largest rows | 213 | 95.4 | 141 | 92.1 | 2.31 |
| weather, real | then a question on other columns | weather 20: Detail rows: the 100 deepest snows of February 1949 | 172 | 55.3 | 53.0 | 92.6 | 3.24 |
| sensors, 10 M | questions | sensors N03: by the hour of a moment | 124 | 16.4 | 55.2 | 32.6 | 7.58 |
| tasks, 10 M | first runs | tasks N06: one identifier, its rows | 107 | 2.6 | 13.2 | 19.8 | 40.65 |
| freight, 10 M | a file opened cold, to the first answer | freight O3: largest rows | 258 | 186 | 161 | 201 | 1.61 |
| ledger, 10 M | a file opened cold, to the first answer | ledger O3: largest rows | 168 | 74.1 | 85.6 | 88.3 | 2.27 |
| events, 10 M | first runs | events N04: by the hour of a moment | 114 | 23.8 | 76.1 | 47.7 | 4.79 |
| calls, 10 M | first runs | calls N07: one identifier, added up | 90.9 | 2.1 | 4.3 | 10.2 | 44.16 |
| meters, 10 M | first runs | meters 03: matrix with its totals | 101 | 14.3 | 29.2 | 42.7 | 7.05 |
| members, 10 M | a file opened cold, to the first answer | members O1: card: sum, average, rows | 107 | 28.1 | 23.2 | 29.9 | 4.61 |
| members, 10 M | a file opened cold, to the first answer | members O2: list slicer | 113 | 28.9 | 31.5 | 40.9 | 3.89 |
| meters, 10 M | first runs | meters 09: standard deviation | 106 | 22.8 | 35.2 | 34.1 | 4.65 |
| survey, 10 M | a file opened cold, to the first answer | survey O3: largest rows | 167 | 115 | 122 | 92.3 | 1.81 |
| claims, 10 M | lists of rows | claims N07: one identifier, its rows | 76.7 | 2.6 | 10.2 | 17.8 | 29.76 |
| tasks, 10 M | a file opened cold, to the first answer | tasks O1: card: sum, average, rows | 95.5 | 22.3 | 42.8 | 45.6 | 4.29 |
| members, 10 M | a file opened cold, to the first answer | members O3: largest rows | 113 | 43.0 | 49.5 | 52.8 | 2.63 |
| wide, 10 M | a file opened cold, to the first answer | wide O3: largest rows | 291 | 222 | 253 | 443 | 1.31 |
| scenes, real | a file opened cold, to the first answer | scenes 05: Three slicers together: clear scenes of Landsat 8 since 2015, by month | 112 | 45.0 | 54.0 | 81.4 | 2.49 |
| events, 10 M | a file opened cold, to the first answer | events O1: card: sum, average, rows | 114 | 47.5 | 57.1 | 57.8 | 2.41 |
| members, 10 M | first runs | members N04: one identifier, added up | 69.0 | 3.2 | 4.4 | 7.1 | 21.26 |
| freight, 10 M | lists of rows | freight N11: one identifier, its rows | 82.5 | 20.8 | 17.7 | 30.8 | 4.66 |
| meters, 1 M | loading (composed) | loading: the columns the questions name, to the first answer | 93.5 | 53.8 | 31.1 | 53.1 | 3.00 |
| members, 10 M | loading every column | loading: every column of every table | 309 | 552 | 247 | 345 | 1.25 |
| ledger, 10 M | then a question on other columns | ledger O2: list slicer | 126 | 63.6 | 72.2 | 82.4 | 1.97 |
| scenes, real | first runs | scenes 20: Table: average width in degrees by satellite, a sum on two columns | 80.8 | 54.4 | 20.2 | 30.5 | 3.99 |
| claims, 10 M | first runs | claims N07: one identifier, its rows | 61.9 | 2.7 | 10.2 | 18.9 | 23.31 |
| orders, 10 M | a file opened cold, to the first answer | orders O2: list slicer | 110 | 51.0 | 50.9 | 80.8 | 2.16 |
| freight, 10 M | first runs | freight N11: one identifier, its rows | 76.9 | 18.6 | 18.0 | 29.8 | 4.27 |
| captures, 10 M | lists of rows | captures N08: one identifier, its rows | 59.5 | 1.4 | 9.3 | 10.9 | 42.54 |
| captures, 10 M | first runs | captures N08: one identifier, its rows | 59.1 | 1.6 | 7.6 | 14.9 | 37.64 |
| members, 10 M | first runs | members 01: list slicer | 65.2 | 8.6 | 44.8 | 68.7 | 7.56 |
| claims, 10 M | a file opened cold, to the first answer | claims O2: list slicer | 95.7 | 40.6 | 54.1 | 90.4 | 2.36 |
| tasks, 10 M | lists of rows | tasks N06: one identifier, its rows | 57.4 | 2.5 | 11.5 | 17.3 | 22.81 |
| events, 10 M | questions | events N04: by the hour of a moment | 77.4 | 22.8 | 62.4 | 32.4 | 3.39 |
| calls, 1 M | composed, the others | calls C10: three keys; a value for each member, folded; filter on the facts; expression on each row | 70.8 | 16.5 | 31.0 | 56.6 | 4.29 |
| events, 10 M | a file opened cold, to the first answer | events O2: list slicer | 84.5 | 37.0 | 30.9 | 40.9 | 2.73 |
| meters, 10 M | a file opened cold, to the first answer | meters O3: largest rows | 69.6 | 17.3 | 109 | 60.1 | 4.03 |
| scenes, real | first runs | scenes 04: Matrix with totals: bytes by satellite and category | 77.1 | 56.6 | 26.4 | 255 | 2.92 |
| calls, 10 M | a file opened cold, to the first answer | calls O1: card: sum, average, rows | 79.4 | 29.1 | 41.4 | 35.1 | 2.73 |
| wide, 10 M | lists of rows | wide N07: one identifier, its rows | 57.0 | 18.2 | 7.4 | 17.8 | 7.72 |
| ledger, 10 M | first runs | ledger N06: one identifier, added up | 53.3 | 3.7 | 12.9 | 14.5 | 14.48 |
| ledger, 10 M | first runs | ledger N01: by the first letters of a text | 87.7 | 114 | 39.9 | 44.3 | 2.20 |
| wide, 10 M | first runs | wide N07: one identifier, its rows | 58.3 | 19.2 | 11.0 | 16.9 | 5.29 |
| stock, 10 M | a file opened cold, to the first answer | stock O1: card: sum, average, rows | 71.2 | 24.0 | 43.5 | 44.3 | 2.96 |
| claims, 10 M | a file opened cold, to the first answer | claims O1: card: sum, average, rows | 105 | 57.4 | 91.9 | 94.1 | 1.82 |
| members, 10 M | first runs | members 30: table of columns of many values | 324 | 277 | 296 | 397 | 1.17 |
| claims, 10 M | a file opened cold, to the first answer | claims O3: largest rows | 249 | 207 | 247 | 203 | 1.23 |
| scenes, real | a file opened cold, to the first answer | scenes 16: The heaviest 100 scenes | 183 | 138 | 232 | 271 | 1.32 |
| events, 10 M | then a question on other columns | events O3: largest rows | 58.9 | 16.6 | 18.0 | 28.5 | 3.56 |
| orders, 10 M | then a question on other columns | orders O3: largest rows | 72.7 | 31.4 | 32.5 | 53.5 | 2.32 |
| captures, 10 M | first runs | captures 02: text looked for in an identifier | 84.5 | 59.1 | 62.1 | 43.7 | 1.93 |
| claims, 10 M | first runs | claims N06: one identifier, added up | 43.2 | 4.0 | 12.5 | 34.3 | 10.91 |
| freight, 10 M | a file opened cold, to the first answer | freight O2: list slicer | 82.1 | 43.5 | 48.8 | 80.1 | 1.89 |
| wide, 1 M | composed, a column of the query | wide C14: three keys; key made of a text; a key that is a column of the query; filter on a piece of text; conditional value; expression on each row; the largest first | 55.1 | 19.4 | 29.5 | 16.9 | 3.25 |
| zones, 10 M | questions | zones 24: SUMX of a product | 59.9 | 23.4 | 35.7 | 22.4 | 2.67 |
| survey, 10 M | a file opened cold, to the first answer | survey O1: card: sum, average, rows | 72.6 | 46.7 | 35.9 | 36.9 | 2.02 |
| zones, 10 M | first runs | zones 24: SUMX of a product | 59.6 | 23.1 | 30.8 | 26.8 | 2.58 |
| survey, 10 M | then a question on other columns | survey O2: list slicer | 104 | 73.6 | 100 | 67.9 | 1.54 |
| wide, 10 M | first runs | wide N06: one identifier, added up | 45.8 | 20.8 | 10.3 | 18.1 | 4.43 |
| calls, 10 M | a file opened cold, to the first answer | calls O2: list slicer | 63.7 | 28.6 | 41.5 | 73.2 | 2.22 |
| calls, 10 M | a file opened cold, to the first answer | calls O3: largest rows | 119 | 83.8 | 99.1 | 92.6 | 1.42 |
| sensors, 10 M | loading | loading: the columns the questions name, to the first answer | 206 | 287 | 171 | 185 | 1.20 |
| members, 10 M | then a question on other columns | members O2: list slicer | 47.6 | 13.6 | 35.9 | 34.4 | 3.49 |
| gauges, 10 M | a file opened cold, to the first answer | gauges O3: largest rows | 96.0 | 62.3 | 104 | 126 | 1.54 |
| sensors, 10 M | a file opened cold, to the first answer | sensors O1: card: sum, average, rows | 79.2 | 46.2 | 46.4 | 52.2 | 1.71 |
| gauges, 10 M | first runs | gauges 19: standard deviation | 49.7 | 18.1 | 42.6 | 62.6 | 2.75 |
| claims, 10 M | then a question on other columns | claims O2: list slicer | 225 | 193 | 217 | 202 | 1.16 |
| captures, 10 M | a file opened cold, to the first answer | captures O2: list slicer | 78.1 | 46.5 | 64.8 | 85.3 | 1.68 |
| meters, 1 M | composed, a column of the query | meters C01: three keys; key made of a date; key of bands; a key that is a column of the query; members kept by their value; filter on the facts; conditional value; distinct count | 37.3 | 6.1 | 7.6 | 18.7 | 6.10 |
| stock, 10 M | a file opened cold, to the first answer | stock O2: list slicer | 69.6 | 46.0 | 38.8 | 73.6 | 1.79 |
| captures, 10 M | first runs | captures N07: one identifier, added up | 34.2 | 3.6 | 9.9 | 20.7 | 9.42 |
| scenes, real | then a question on other columns | scenes 16: The heaviest 100 scenes | 63.6 | 33.1 | 42.0 | 66.8 | 1.92 |
| zones, 10 M | a file opened cold, to the first answer | zones O2: list slicer | 96.5 | 76.9 | 66.2 | 137 | 1.46 |
| meters, 10 M | then a question on other columns | meters O2: list slicer | 33.0 | 2.8 | 91.6 | 37.9 | 11.73 |
| claims, 1 M | composed, a column of the query | claims C09: two keys; key of bands; a key that is a column of the query; filter on the facts; groups kept by their value | 37.0 | 7.2 | 12.9 | 46.0 | 5.18 |
| sensors, 10 M | a file opened cold, to the first answer | sensors O2: list slicer | 82.8 | 53.5 | 58.7 | 82.4 | 1.55 |
| tasks, 10 M | first runs | tasks N05: one identifier, added up | 33.0 | 3.7 | 23.3 | 25.6 | 8.82 |
| wide, 10 M | then a question on other columns | wide O2: list slicer | 215 | 186 | 217 | 380 | 1.16 |
| gauges, 10 M | a file opened cold, to the first answer | gauges O2: list slicer | 68.8 | 40.2 | 41.4 | 88.7 | 1.71 |
| claims, 10 M | then a question on other columns | claims O3: largest rows | 57.2 | 28.8 | 36.3 | 83.9 | 1.99 |
| zones, 10 M | a file opened cold, to the first answer | zones O1: card: sum, average, rows | 91.3 | 63.7 | 63.0 | 75.9 | 1.45 |
| wide, 1 M | composed, a column of the query | wide C19: two keys; key made of a date; key of bands; a key that is a column of the query; a value under a condition on another; rank | 37.0 | 8.8 | 17.6 | 14.5 | 4.21 |
| ledger, 10 M | a file opened cold, to the first answer | ledger O1: card: sum, average, rows | 54.5 | 26.6 | 34.0 | 32.4 | 2.05 |
| meters, 10 M | a file opened cold, to the first answer | meters O1: card: sum, average, rows | 59.7 | 32.0 | 57.6 | 60.0 | 1.86 |
| calls, 10 M | then a question on other columns | calls O2: list slicer | 99.6 | 72.5 | 103 | 81.7 | 1.37 |
| wide, 10 M | a file opened cold, to the first answer | wide O1: card: sum, average, rows | 80.5 | 53.9 | 79.7 | 111 | 1.49 |
| freight, 10 M | then a question on other columns | freight O3: largest rows | 56.9 | 30.9 | 33.4 | 75.1 | 1.84 |
| scenes, real | then a question on other columns | scenes 01: Cards: scenes, bytes, places, days | 55.9 | 30.6 | 37.6 | 66.4 | 1.83 |
| members, 1 M | composed, a column of the query | members C04: two keys; key made of a text; a key that is a column of the query; filter on the facts; filter on a piece of text; filter on a table around; groups kept by their value; the largest first | 35.7 | 10.9 | 11.1 | 48.8 | 3.28 |
| gauges, 10 M | then a question on other columns | gauges O2: list slicer | 62.3 | 37.9 | 87.4 | 104 | 1.64 |
| zones, 10 M | then a question on other columns | zones O3: largest rows | 78.7 | 54.5 | 56.3 | 121 | 1.44 |
| orders, 10 M | a file opened cold, to the first answer | orders O1: card: sum, average, rows | 71.5 | 47.3 | 56.6 | 62.0 | 1.51 |
| members, 10 M | then a question on other columns | members O3: largest rows | 34.7 | 10.6 | 16.4 | 26.6 | 3.27 |
| calls, 10 M | then a question on other columns | calls O3: largest rows | 37.1 | 13.1 | 28.2 | 61.5 | 2.84 |
| scenes, real | then a question on other columns | scenes 05: Three slicers together: clear scenes of Landsat 8 since 2015, by month | 149 | 126 | 221 | 254 | 1.19 |
| zones, 1 M | loading (composed) | loading: the columns the questions name, to the first answer | 68.8 | 55.3 | 45.2 | 58.6 | 1.52 |
| members, 1 M | composed, a column of the query | members C11: one key; key made of a date; a key that is a column of the query; conditional value; the largest first | 35.6 | 19.0 | 12.6 | 31.6 | 2.83 |
| claims, 10 M | first runs | claims 01: text looked for in an identifier | 87.3 | 92.8 | 68.9 | 64.4 | 1.36 |
| orders, 10 M | then a question on other columns | orders O1: card: sum, average, rows | 57.2 | 41.6 | 34.8 | 66.0 | 1.64 |
| gauges, 10 M | a file opened cold, to the first answer | gauges O1: card: sum, average, rows | 80.4 | 58.1 | 82.7 | 75.1 | 1.38 |
| captures, 1 M | loading (composed) | loading: the columns the questions name, to the first answer | 88.6 | 101 | 66.5 | 66.5 | 1.33 |
| tasks, 10 M | a file opened cold, to the first answer | tasks O2: list slicer | 68.3 | 46.4 | 54.1 | 89.0 | 1.47 |
| survey, 10 M | first runs | survey 03: text looked for in an identifier | 45.7 | 57.0 | 25.5 | 36.8 | 1.80 |
| staff, 10 M | a file opened cold, to the first answer | staff O2: list slicer | 54.0 | 34.3 | 70.9 | 74.9 | 1.57 |
| events, 1 M | composed, a column of the query | events C18: one key; key made of a text; a key that is a column of the query; deep expression | 45.6 | 28.5 | 26.0 | 43.5 | 1.75 |
| ledger, 10 M | a file opened cold, to the first answer | ledger O2: list slicer | 57.6 | 38.3 | 39.9 | 58.7 | 1.51 |
| weather, real | questions | weather 27: A chosen measure: rain, high or readings, by state | 54.9 | 199 | 36.5 | 89.8 | 1.51 |
| staff, 10 M | a file opened cold, to the first answer | staff O1: card: sum, average, rows | 44.2 | 26.6 | 32.0 | 38.4 | 1.66 |
| gauges, 10 M | then a question on other columns | gauges O3: largest rows | 45.5 | 29.0 | 28.2 | 64.8 | 1.61 |
| scenes, real | first runs | scenes 18: Table by level of processing: scenes, bytes, smallest, largest | 28.8 | 11.7 | 24.8 | 43.5 | 2.47 |
| freight, 10 M | a file opened cold, to the first answer | freight O1: card: sum, average, rows | 57.4 | 40.8 | 51.8 | 67.8 | 1.41 |
| events, 10 M | first runs | events 03: two slicers | 31.9 | 15.5 | 16.3 | 48.3 | 2.06 |
| wide, 1 M | composed, a column of the query | wide C05: two keys; key made of a date; a key that is a column of the query; beside a total; filter on the facts; conditional value; deep expression; groups kept by their value; the largest first | 22.8 | 6.4 | 6.8 | 6.7 | 3.54 |
| ledger, 10 M | first runs | ledger N07: one identifier, its rows | 18.3 | 2.4 | 9.3 | 17.1 | 7.70 |
| sensors, 10 M | first runs | sensors 10: SUMX of a FILTER | 34.6 | 19.0 | 20.7 | 21.2 | 1.82 |
| gauges, 1 M | composed, a column of the query | gauges C02: two keys; key of bands; a key that is a column of the query; filter on the facts; filter on a piece of text; the largest first | 23.1 | 8.9 | 8.0 | 16.1 | 2.90 |
| gauges, 10 M | first runs | gauges 29: table of columns of many values | 75.7 | 60.8 | 77.4 | 76.2 | 1.25 |
| freight, 10 M | first runs | freight N10: one identifier, added up | 34.3 | 19.5 | 22.8 | 30.3 | 1.76 |
| ledger, 10 M | lists of rows | ledger N07: one identifier, its rows | 17.9 | 3.4 | 9.3 | 12.6 | 5.21 |
| calls, 10 M | loading every column | loading: every column of every table | 113 | 193 | 99.5 | 141 | 1.14 |
| weather, real | first runs | weather 27: A chosen measure: rain, high or readings, by state | 55.4 | 181 | 42.3 | 89.0 | 1.31 |
| captures, 1 M | composed, a column of the query | captures C02: two keys; key of bands; a key that is a column of the query; beside a total; filter on a table around; the largest first | 21.5 | 8.6 | 11.5 | 23.2 | 2.48 |
| sensors, 1 M | composed, a column of the query | sensors C09: two keys; key of bands; a key that is a column of the query; filter on the facts; members kept by their value; distinct count | 20.8 | 8.5 | 15.7 | 17.9 | 2.47 |
| gauges, 1 M | composed, a column of the query | gauges C08: two keys; key of bands; a key that is a column of the query; two values together; the largest first | 17.3 | 4.9 | 8.1 | 25.8 | 3.50 |
| captures, 1 M | composed, a column of the query | captures C01: two keys; key of bands; a key that is a column of the query; filter on a table around; filter on a piece of text; conditional value | 21.0 | 13.5 | 9.0 | 18.5 | 2.33 |
| flights, real | a file opened cold, to the first answer | flights 05: Slicers on three tables: summer flights of large planes to the west, by airline | 25.7 | 14.4 | 15.8 | 33.8 | 1.79 |
| ledger, 10 M | then a question on other columns | ledger O3: largest rows | 37.0 | 28.6 | 26.0 | 45.2 | 1.42 |
| meters, 10 M | a file opened cold, to the first answer | meters O2: list slicer | 62.9 | 52.1 | 52.5 | 64.2 | 1.21 |
| sensors, 10 M | then a question on other columns | sensors O3: largest rows | 49.6 | 40.9 | 39.0 | 76.2 | 1.27 |
| events, 10 M | first runs | events N09: one identifier, its rows | 13.0 | 2.5 | 3.7 | 9.9 | 5.18 |
| staff, 10 M | then a question on other columns | staff O3: largest rows | 36.9 | 26.7 | 57.8 | 61.1 | 1.38 |
| events, 10 M | lists of rows | events N09: one identifier, its rows | 12.3 | 2.3 | 3.4 | 8.9 | 5.46 |
| orders, 10 M | first runs | orders N05: one identifier, added up | 15.9 | 8.6 | 5.9 | 14.3 | 2.71 |
| events, 1 M | loading (composed) | loading: the columns the questions name, to the first answer | 88.4 | 125 | 78.4 | 111 | 1.13 |
| weather, real | then a question on other columns | weather 05: Four slicers together: temperatures of the third quarter of 1949 by American state | 26.5 | 17.7 | 16.6 | 60.0 | 1.59 |
| members, 1 M | composed, a column of the query | members C14: two keys; key made of a date; a key that is a column of the query; filter on the facts; the largest first | 18.5 | 8.8 | 8.7 | 14.0 | 2.12 |
| stock, 10 M | then a question on other columns | stock O1: card: sum, average, rows | 41.5 | 33.9 | 32.0 | 65.4 | 1.30 |
| events, 1 M | composed, a column of the query | events C05: one key; key of bands; a key that is a column of the query | 16.6 | 7.2 | 9.0 | 12.7 | 2.32 |
| survey, 1 M | composed, a column of the query | survey C08: two keys; key made of a date; a key that is a column of the query; filter on the facts; filter on a piece of text; the largest first | 12.6 | 3.2 | 7.2 | 6.4 | 3.89 |
| members, 1 M | composed, the others | members C17: one key; key of many values; beside a total; filter on a table around; the largest first | 27.2 | 31.4 | 18.2 | 40.4 | 1.50 |
| sensors, 1 M | loading (composed) | loading: the columns the questions name, to the first answer | 53.4 | 95.1 | 44.5 | 60.0 | 1.20 |
| scenes, real | first runs | scenes 17: A box on the map: scenes over the Alps by year | 18.1 | 14.3 | 9.3 | 30.4 | 1.96 |
| flights, real | then a question on other columns | flights 01: Cards: flights, cancelled, average delay | 15.9 | 7.2 | 14.2 | 26.5 | 2.20 |
| members, 10 M | questions | members 01: list slicer | 14.0 | 5.3 | 39.6 | 80.2 | 2.63 |
| meters, 10 M | first runs | meters 10: least, largest, average | 30.0 | 25.5 | 21.3 | 35.7 | 1.40 |
| calls, 10 M | then a question on other columns | calls O1: card: sum, average, rows | 20.6 | 12.1 | 31.0 | 60.1 | 1.70 |
| calls, 1 M | composed, a column of the query | calls C04: two keys; key of bands; a key that is a column of the query; filter on a table around | 13.4 | 5.0 | 6.0 | 13.3 | 2.71 |
| flights, real | a file opened cold, to the first answer | flights 09: Detail rows: delays of more than ten hours | 18.3 | 10.2 | 9.9 | 13.5 | 1.85 |
| sensors, 1 M | composed, a column of the query | sensors C11: one key; key of bands; a key that is a column of the query; two values together; filter on the facts; distinct count; the largest first | 12.2 | 5.6 | 4.3 | 10.3 | 2.81 |
| calls, 10 M | first runs | calls 24: by three columns | 39.3 | 31.4 | 44.4 | 57.9 | 1.25 |
| sensors, 10 M | first runs | sensors N07: one identifier, its rows | 17.3 | 16.2 | 9.5 | 24.7 | 1.81 |
| survey, 10 M | then a question on other columns | survey O3: largest rows | 54.2 | 46.5 | 68.5 | 78.6 | 1.17 |
| events, 10 M | questions | events N08: one identifier, added up | 10.6 | 2.9 | 6.8 | 26.6 | 3.62 |
| sensors, 1 M | composed, a column of the query | sensors C01: two keys; key of bands; a key that is a column of the query; two values together; filter on the facts; filter on a table around; conditional value; deep expression; the largest first | 12.2 | 4.8 | 5.9 | 9.4 | 2.57 |
| scenes, real | questions | scenes 18: Table by level of processing: scenes, bytes, smallest, largest | 18.5 | 11.0 | 23.8 | 36.6 | 1.68 |
| ledger, 1 M | composed, a column of the query | ledger C07: one key; key made of a date; a key that is a column of the query; a value for each member, folded; filter on the facts | 11.4 | 4.5 | 5.7 | 8.6 | 2.51 |
| zones, 10 M | first runs | zones 09: measures three deep | 22.3 | 15.5 | 31.7 | 22.2 | 1.44 |
| events, 1 M | composed, a column of the query | events C01: two keys; key of bands; a key that is a column of the query; the largest first | 17.9 | 11.1 | 13.5 | 18.2 | 1.60 |
| staff, 1 M | composed, a column of the query | staff C18: three keys; key of bands; key made of a text; a key that is a column of the query; beside a total; filter on a table around; filter on the facts; groups kept by their value | 13.3 | 6.6 | 8.2 | 23.4 | 2.01 |
| calls, 1 M | composed, a column of the query | calls C17: one key; key of bands; a key that is a column of the query; filter on the facts; the largest first | 9.9 | 4.1 | 3.4 | 8.9 | 2.93 |
| members, 10 M | first runs | members 12: rows past a number | 11.2 | 7.3 | 4.8 | 10.4 | 2.36 |
| staff, 1 M | composed, a column of the query | staff C19: two keys; key of bands; a key that is a column of the query; beside a total; filter on the facts; conditional value | 11.0 | 4.9 | 4.5 | 8.3 | 2.42 |
| sensors, 10 M | lists of rows | sensors N07: one identifier, its rows | 15.4 | 16.1 | 9.0 | 22.4 | 1.71 |
| meters, 10 M | questions | meters 10: least, largest, average | 27.8 | 22.7 | 21.4 | 35.3 | 1.30 |
| captures, 10 M | first runs | captures 01: two ranges, a box on a map | 20.3 | 14.0 | 15.9 | 33.7 | 1.45 |
| stock, 10 M | then a question on other columns | stock O3: largest rows | 35.9 | 32.6 | 29.7 | 62.9 | 1.21 |
| claims, 1 M | composed, the others | claims C01: two keys; a value for each member, folded; two values together; filter on a table around; conditional value; distinct count | 14.6 | 23.7 | 8.4 | 78.6 | 1.74 |
| sensors, 1 M | composed, a column of the query | sensors C15: one key; key of bands; a key that is a column of the query; members kept by their value | 10.8 | 4.8 | 7.2 | 10.8 | 2.27 |
| calls, 10 M | questions | calls 24: by three columns | 35.3 | 29.4 | 43.4 | 57.0 | 1.20 |
| staff, 10 M | then a question on other columns | staff O1: card: sum, average, rows | 29.3 | 23.4 | 60.8 | 64.1 | 1.25 |
| members, 1 M | composed, the others | members C02: three keys; filter on a table around; conditional value; distinct count | 14.1 | 10.3 | 8.3 | 22.7 | 1.70 |
| calls, 10 M | first runs | calls N08: one identifier, its rows | 7.1 | 1.3 | 4.1 | 9.0 | 5.38 |
| survey, 1 M | composed, the others | survey C15: one key; beside a total; filter on a table around; expression on each row | 14.1 | 19.2 | 8.4 | 33.9 | 1.68 |
| flights, real | a file opened cold, to the first answer | flights 01: Cards: flights, cancelled, average delay | 14.5 | 10.1 | 8.7 | 12.5 | 1.65 |
| tasks, 10 M | then a question on other columns | tasks O3: largest rows | 41.5 | 35.9 | 51.0 | 83.7 | 1.16 |
| orders, 1 M | composed, a column of the query | orders C13: two keys; key made of a date; a key that is a column of the query; a value for each member, folded; the largest first | 50.0 | 44.7 | 68.9 | 196 | 1.12 |
| freight, 10 M | then a question on other columns | freight O1: card: sum, average, rows | 46.0 | 40.8 | 44.8 | 75.6 | 1.13 |
| flights, real | first runs | flights 08: Table by plane: flights, miles, average delay | 9.4 | 7.3 | 4.3 | 7.8 | 2.17 |
| sensors, 1 M | composed, a column of the query | sensors C03: two keys; key made of a text; a key that is a column of the query; filter on a table around; filter on the facts; distinct count | 11.1 | 6.1 | 9.0 | 9.5 | 1.83 |
| flights, real | then a question on other columns | flights 09: Detail rows: delays of more than ten hours | 11.3 | 6.4 | 14.2 | 24.8 | 1.76 |
| wide, 1 M | composed, the others | wide C04: no group; a value under a condition on another; filter on the facts | 7.6 | 4.6 | 2.8 | 4.7 | 2.76 |
| captures, 1 M | composed, a column of the query | captures C07: one key; key of bands; a key that is a column of the query; filter on a table around | 8.2 | 7.3 | 3.5 | 5.0 | 2.33 |
| captures, 1 M | composed, a column of the query | captures C12: two keys; key of bands; a key that is a column of the query; rank | 9.3 | 4.6 | 7.7 | 8.9 | 2.01 |
| ledger, 10 M | first runs | ledger 03: SUMX of a product | 25.3 | 20.7 | 29.6 | 22.6 | 1.22 |
| calls, 10 M | lists of rows | calls N08: one identifier, its rows | 5.9 | 1.3 | 3.2 | 8.3 | 4.54 |
| meters, 1 M | composed, a column of the query | meters C04: two keys; a value for each member, folded; filter on a table around; distinct count; expression on each row; groups kept by their value; the largest first | 15.3 | 10.8 | 12.1 | 13.7 | 1.42 |
| gauges, 10 M | questions | gauges 19: standard deviation | 22.6 | 18.1 | 41.3 | 44.9 | 1.25 |
| events, 10 M | first runs | events 02: SUMX of a product | 19.9 | 15.4 | 25.0 | 48.2 | 1.29 |
| sensors, 10 M | questions | sensors 10: SUMX of a FILTER | 23.7 | 20.5 | 19.3 | 27.7 | 1.23 |
| staff, 1 M | composed, a column of the query | staff C11: one key; key of bands; a key that is a column of the query; beside a total; filter on a table around; the largest first | 7.9 | 3.6 | 4.2 | 6.5 | 2.23 |
| calls, 1 M | loading (composed) | loading: the columns the questions name, to the first answer | 31.3 | 53.0 | 26.9 | 40.4 | 1.16 |
| gauges, 1 M | composed, a column of the query | gauges C06: one key; key made of a text; a key that is a column of the query; filter on a table around; distinct count | 8.7 | 4.4 | 4.6 | 7.2 | 1.98 |
| scenes, real | questions | scenes 21: Gigabytes since January, the year before, and the growth, by month since 2013 | 19.9 | 16.3 | 15.8 | 38.6 | 1.26 |
| scenes, real | first runs | scenes 21: Gigabytes since January, the year before, and the growth, by month since 2013 | 22.0 | 18.0 | 21.6 | 38.6 | 1.23 |
| claims, 10 M | questions | claims N06: one identifier, added up | 7.1 | 3.1 | 12.5 | 17.3 | 2.29 |
| meters, 1 M | composed, a column of the query | meters C10: one key; key of bands; a key that is a column of the query; beside a total | 7.4 | 3.4 | 5.9 | 11.0 | 2.18 |
| events, 1 M | composed, a column of the query | events C17: one key; key of bands; a key that is a column of the query | 8.8 | 5.0 | 12.2 | 9.2 | 1.77 |
| calls, 1 M | composed, the others | calls C03: three keys; beside a total | 13.2 | 9.4 | 12.3 | 21.1 | 1.41 |
| survey, 10 M | questions | survey 23: two slicers | 25.0 | 32.0 | 21.3 | 56.7 | 1.17 |
| members, 10 M | lists of rows | members 12: rows past a number | 8.8 | 6.8 | 5.2 | 10.8 | 1.68 |
| wide, 1 M | composed, a column of the query | wide C01: two keys; key made of a date; a key that is a column of the query; the largest first | 11.2 | 7.7 | 8.5 | 10.1 | 1.45 |
| captures, 1 M | composed, a column of the query | captures C13: two keys; key made of a date; a key that is a column of the query; two values together | 7.9 | 4.6 | 6.9 | 6.8 | 1.72 |
| members, 10 M | lists of rows | members N05: one identifier, its rows | 4.9 | 1.8 | 2.3 | 4.8 | 2.78 |
| zones, 1 M | composed, a column of the query | zones C04: one key; key made of a text; a key that is a column of the query; two values together; beside a total | 9.5 | 6.4 | 8.0 | 12.2 | 1.47 |
| captures, 10 M | first runs | captures 18: SUMX of a FILTER | 18.2 | 15.3 | 15.6 | 19.0 | 1.19 |
| claims, 10 M | then a question on other columns | claims O1: card: sum, average, rows | 31.3 | 28.4 | 47.3 | 86.3 | 1.10 |
| zones, 1 M | composed, a column of the query | zones C03: one key; key made of a date; a key that is a column of the query; members kept by their value; filter on a table around; the largest first | 10.2 | 7.4 | 11.8 | 13.2 | 1.38 |
| zones, 1 M | composed, a column of the query | zones C14: two keys; key made of a text; a key that is a column of the query; filter on a table around; filter on the facts | 7.6 | 4.8 | 5.3 | 7.7 | 1.58 |
| survey, 10 M | first runs | survey N06: one identifier, its rows | 6.2 | 24.4 | 3.4 | 13.7 | 1.81 |
| events, 1 M | composed, the others | events C08: one key; key of many values; filter on the facts; the largest first | 10.8 | 8.3 | 10.6 | 17.8 | 1.31 |
| survey, 10 M | lists of rows | survey N06: one identifier, its rows | 5.9 | 24.8 | 3.5 | 14.4 | 1.72 |
| stock, 1 M | composed, a column of the query | stock C14: two keys; key made of a date; a key made by GROUPBY | 6.8 | 4.4 | 7.1 | 7.9 | 1.56 |
| wide, 10 M | first runs | wide N01: by a piece between two marks | 16.7 | 14.3 | 17.5 | 38.5 | 1.17 |
| members, 10 M | first runs | members N05: one identifier, its rows | 4.7 | 2.2 | 2.6 | 5.8 | 2.08 |
| survey, 10 M | first runs | survey 23: two slicers | 25.7 | 30.2 | 23.4 | 61.3 | 1.10 |
| meters, 10 M | lists of rows | meters N06: one identifier, its rows | 5.0 | 2.7 | 4.5 | 8.7 | 1.86 |
| meters, 10 M | first runs | meters N06: one identifier, its rows | 5.3 | 3.0 | 4.3 | 12.8 | 1.77 |
| sensors, 1 M | composed, a column of the query | sensors C14: one key; key of bands; a key that is a column of the query; filter on the facts; members kept by their value; filter on a piece of text; conditional value; groups kept by their value | 13.3 | 11.0 | 25.8 | 49.4 | 1.21 |
| tasks, 10 M | questions | tasks N05: one identifier, added up | 5.5 | 3.2 | 14.8 | 20.2 | 1.71 |
| calls, 10 M | first runs | calls 11: rows past a number | 5.5 | 3.4 | 5.3 | 18.0 | 1.62 |
| events, 10 M | then a question on other columns | events O1: card: sum, average, rows | 20.6 | 21.0 | 18.6 | 28.2 | 1.11 |
| meters, 1 M | composed, a column of the query | meters C20: one key; key made of a date; a key that is a column of the query; filter on a piece of text | 4.3 | 2.3 | 4.3 | 7.0 | 1.85 |
| members, 1 M | composed, a column of the query | members C20: two keys; key of bands; a key that is a column of the query | 7.9 | 6.0 | 7.4 | 17.3 | 1.31 |
| captures, 10 M | questions | captures 18: SUMX of a FILTER | 16.7 | 14.9 | 15.6 | 18.6 | 1.12 |
| gauges, 1 M | composed, a column of the query | gauges C04: two keys; key of bands; a key that is a column of the query; last year | 9.9 | 8.1 | 15.0 | 49.1 | 1.22 |
| flights, real | then a question on other columns | flights 05: Slicers on three tables: summer flights of large planes to the west, by airline | 4.3 | 2.7 | 4.0 | 5.9 | 1.63 |
| ledger, 1 M | composed, a column of the query | ledger C15: one key; key made of a date; a key that is a column of the query; rank; filter on a table around; distinct count; the largest first | 11.6 | 9.9 | 14.1 | 18.5 | 1.17 |
| wide, 10 M | questions | wide N01: by a piece between two marks | 15.1 | 13.4 | 18.0 | 33.1 | 1.12 |
| members, 10 M | questions | members N04: one identifier, added up | 3.9 | 2.3 | 2.9 | 6.0 | 1.67 |
| wide, 1 M | composed, the others | wide C13: three keys; a value for each member, folded; the largest first | 11.3 | 9.9 | 18.4 | 16.3 | 1.15 |
| gauges, 1 M | composed, a column of the query | gauges C07: two keys; key made of a date; key of bands; a key that is a column of the query; rank; the largest first | 10.5 | 9.1 | 15.2 | 49.5 | 1.16 |
| wide, 1 M | composed, the others | wide C20: one key; two values together; filter on the facts; deep expression; the largest first | 7.0 | 5.7 | 5.7 | 9.9 | 1.23 |
| calls, 10 M | questions | calls N07: one identifier, added up | 2.7 | 1.4 | 4.3 | 8.5 | 1.87 |
| orders, 10 M | questions | orders N05: one identifier, added up | 6.8 | 7.0 | 5.6 | 9.7 | 1.21 |
| ledger, 1 M | composed, a column of the query | ledger C18: two keys; key of bands; a key that is a column of the query; distinct count; the largest first | 11.8 | 10.8 | 10.7 | 24.4 | 1.11 |
| captures, 10 M | questions | captures 01: two ranges, a box on a map | 11.1 | 12.8 | 10.1 | 24.3 | 1.11 |
| events, 1 M | composed, the others | events C09: one key | 4.4 | 3.3 | 5.9 | 13.0 | 1.31 |
| flights, real | questions | flights 08: Table by plane: flights, miles, average delay | 6.1 | 6.8 | 5.1 | 7.8 | 1.19 |
| ledger, 1 M | composed, a column of the query | ledger C16: two keys; key of bands; a key made by GROUPBY; filter on a piece of text; filter on a table around | 4.6 | 3.6 | 10.6 | 18.2 | 1.27 |
| scenes, real | questions | scenes 29: Scenes of the last 90 days, for each day of 2020 and 2021 | 8.6 | 19.0 | 7.7 | 14.4 | 1.11 |
| calls, 10 M | lists of rows | calls 11: rows past a number | 3.9 | 3.3 | 5.5 | 18.6 | 1.18 |
| gauges, 1 M | composed, a column of the query | gauges C16: one key; key made of a text; a key made by GROUPBY; members kept by their value | 4.2 | 3.7 | 5.3 | 8.8 | 1.15 |
| members, 1 M | composed, the others | members C08: one key; filter on the facts | 3.2 | 2.7 | 3.3 | 5.5 | 1.20 |
| staff, 1 M | composed, a column of the query | staff C09: one key; key made of a date; a key made by GROUPBY; filter on a table around | 4.0 | 3.4 | 5.5 | 10.6 | 1.16 |
| staff, 10 M | lists of rows | staff N06: one identifier, its rows | 2.3 | 1.8 | 3.3 | 10.0 | 1.26 |
| captures, 10 M | questions | captures N07: one identifier, added up | 2.5 | 2.1 | 9.2 | 12.1 | 1.19 |
| staff, 10 M | first runs | staff N06: one identifier, its rows | 2.6 | 2.3 | 3.4 | 10.2 | 1.15 |
| flights, real | first runs | flights 09: Detail rows: delays of more than ten hours | 1.0 | 1.6 | 0.9 | 2.1 | 1.13 |

### Stopped, refused or answered otherwise, 4 threads

- calls, 10 M, questions, calls N06 (30 to 90 measures at once): DataFusion: stopped at 30 s
- claims, 10 M, questions, claims N05 (30 to 90 measures at once): DataFusion: stopped at 30 s
- freight, 10 M, questions, freight 28 (SUMX of a product): DuckDB: another answer; Polars: another answer
- freight, 10 M, questions, freight N09 (30 to 90 measures at once): DataFusion: stopped at 30 s
- freight, 10 M, questions, freight N17 (a condition on one table or another): DataFusion: the process ended
- gauges, 10 M, questions, gauges N04 (30 to 90 measures at once): DataFusion: stopped at 30 s
- meters, 10 M, questions, meters 27 (rank): DuckDB: another answer; Polars: another answer; DataFusion: another answer
- stock, 10 M, questions, stock N05 (30 to 90 measures at once): DataFusion: stopped at 30 s
- stock, 10 M, questions, stock N13 (a condition on one table or another): DataFusion: the process ended

## The questions by what they are in a report, 4 threads

Seconds, added up; the questions and the lists of rows of the totals above.

| In a report | Questions | BIcraft | DuckDB | Polars | DataFusion | First | Level | Behind |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| cards | 25 | 0.02 | 1.07 | 1.34 | 1.41 | 25 | 0 | 0 |
| charts and tables by one to four columns | 176 | 2.45 | 9.16 | 11.0 | 25.0 | 163 | 7 | 6 |
| the same under slicers | 72 | 0.68 | 3.68 | 3.69 | 71.0 (2 at 30 s) | 69 | 0 | 3 |
| matrices with totals | 13 | 0.14 | 0.80 | 1.12 | 4.82 | 13 | 0 | 0 |
| last year, year to date, running totals | 52 | 0.40 | 0.94 | 1.55 | 1.43 | 52 | 0 | 0 |
| how many different customers, products…, in a chart | 20 | 0.37 | 2.26 | 3.35 | 3.49 | 20 | 0 | 0 |
| rankings and top 10 | 100 | 1.34 | 5.12 | 5.95 | 12.6 | 99 | 1 | 0 |
| shares, medians, averages of averages | 64 | 0.98 | 6.60 | 6.49 | 8.58 | 64 | 0 | 0 |
| search box | 35 | 0.52 | 2.07 | 2.12 | 2.32 | 35 | 0 | 0 |
| long tables, the first 500 rows | 34 | 0.86 | 7.98 | 10.7 | 19.9 | 34 | 0 | 0 |
| 30 to 90 measures in one table | 17 | 1.95 | 8.32 | 7.03 | 194.3 (5 at 30 s) | 17 | 0 | 0 |
| one order or customer looked up by its number | 34 | 0.82 | 0.38 | 0.34 | 0.75 | 11 | 2 | 21 |
| lists of rows | 52 | 0.42 | 1.94 | 5.16 | 4.14 | 50 | 0 | 2 |
| a group that is no column: made from a text or a time by the question itself | 43 | 1.90 | 2.59 | 2.61 | 3.52 | 34 | 3 | 6 |
| the questions written for the three real sets | 90 | 1.33 | 9.35 | 4.73 | 8.86 | 83 | 2 | 5 |

## A report of one page, opened, clicked, loaded again, 1 thread

Seconds, the median and, between brackets, the least and the most. DuckDB has two files, its own and Parquet: the faster in the middle counts, and is named. Answered: the figures of the eight visuals are ready; nobody draws them here.

### flights: eight visuals, the slicer is the month

| Moment | BIcraft | DuckDB | Polars | DataFusion |
|---|---:|---:|---:|---:|
| file opened from the disk, page answered | 0.059 (0.058 to 0.060) | 0.046 (0.046 to 0.048), Parquet | 0.049 (0.048 to 0.050) | 0.089 (0.085 to 0.095) |
| then click 1, July | 0.008 (0.007 to 0.008) | 0.013 (0.012 to 0.013) own file | 0.012 (0.011 to 0.012) | 0.018 (0.017 to 0.019) |
| then click 2, January | 0.005 (0.005 to 0.005) | 0.012 (0.011 to 0.012) own file | 0.010 (0.010 to 0.010) | 0.016 (0.016 to 0.017) |
| then click 3, December | 0.005 (0.005 to 0.005) | 0.012 (0.012 to 0.012) own file | 0.010 (0.010 to 0.011) | 0.016 (0.016 to 0.017) |
| data loaded again (every column) | 0.039 (0.037 to 0.040) | 0.090 (0.088 to 0.095) | 0.052 (0.050 to 0.058) | 0.036 (0.035 to 0.037) |
| data loaded again, page answered | 0.060 (0.057 to 0.062) | 0.142 (0.138 to 0.150) | 0.081 (0.078 to 0.088) | 0.085 (0.081 to 0.086) |
| then click 1, July | 0.008 (0.007 to 0.009) | 0.016 (0.015 to 0.017) | 0.010 (0.009 to 0.010) | 0.015 (0.014 to 0.015) |
| then click 2, January | 0.006 (0.005 to 0.006) | 0.014 (0.013 to 0.014) | 0.007 (0.007 to 0.008) | 0.013 (0.013 to 0.014) |
| then click 3, December | 0.006 (0.005 to 0.006) | 0.014 (0.013 to 0.015) | 0.008 (0.007 to 0.008) | 0.013 (0.013 to 0.014) |
| asked again and again: the page without a click | 0.009 (0.008 to 0.012) | 0.048 (0.047 to 0.049) | 0.024 (0.024 to 0.025) | 0.045 (0.043 to 0.046) |
| asked again and again: click on July | 0.005 (0.005 to 0.006) | 0.015 (0.014 to 0.016) | 0.007 (0.007 to 0.008) | 0.014 (0.013 to 0.014) |
| asked again and again: click on January | 0.005 (0.005 to 0.006) | 0.014 (0.013 to 0.015) | 0.007 (0.007 to 0.007) | 0.013 (0.012 to 0.013) |
| asked again and again: click on December | 0.005 (0.005 to 0.006) | 0.014 (0.013 to 0.014) | 0.007 (0.007 to 0.008) | 0.013 (0.013 to 0.014) |
| file on the disk | 8 MB | 10 MB own, 7 MB Parquet | 7 MB | 7 MB |
| most memory, file opened and clicked | 0.06 GB | 0.10 GB | 0.12 GB | 0.17 GB |
| most memory, data loaded and clicked | 0.09 GB | 0.14 GB | 0.16 GB | 0.21 GB |

Visuals: Cards: flights, cancelled, average delay at departure; Bars: flights by airline; Line: flights and average delay on arrival, day by day; Matrix with its totals: flights by airline and airport of departure; Bars: the 10 destinations with the most flights; Columns: flights and cancelled by hour of the day; Table: by airport of departure, planes used, miles flown, share of flights more than 15 minutes late; List: the 100 longest delays.

How each answered the page and each click in memory, its fastest way: DuckDB: each, each, each, each; Polars: together, together, together, kept together; DataFusion: each, kept, kept, kept.

Refused, ended or unlike BIcraft's: none.

### scenes: eight visuals, the slicer is the year

| Moment | BIcraft | DuckDB | Polars | DataFusion |
|---|---:|---:|---:|---:|
| file opened from the disk, page answered | 0.758 (0.748 to 0.797) | 1.075 (1.048 to 1.083) own file | 1.637 (1.587 to 1.650) | 2.276 (2.234 to 2.321) |
| then click 1, 2020 | 0.368 (0.363 to 0.401) | 0.282 (0.276 to 0.283) own file | 0.544 (0.540 to 0.556) | 0.719 (0.702 to 0.734) |
| then click 2, 2014 | 0.087 (0.085 to 0.090) | 0.259 (0.258 to 0.300) own file | 0.541 (0.523 to 0.554) | 0.728 (0.711 to 0.755) |
| then click 3, 2001 | 0.079 (0.078 to 0.088) | 0.218 (0.214 to 0.259) own file | 0.502 (0.496 to 0.519) | 0.723 (0.713 to 0.739) |
| data loaded again (every column) | 2.312 (2.212 to 2.318) | 5.109 (5.008 to 6.003) | 3.070 (2.977 to 3.932) | 2.888 (2.796 to 3.058) |
| data loaded again, page answered | 2.957 (2.844 to 2.965) | 6.125 (6.006 to 7.007) | 3.902 (3.740 to 4.703) | 4.017 (3.961 to 4.219) |
| then click 1, 2020 | 0.729 (0.725 to 0.741) | 0.263 (0.260 to 0.265) | 0.105 (0.103 to 0.111) | 0.150 (0.138 to 0.168) |
| then click 2, 2014 | 0.431 (0.415 to 0.435) | 0.257 (0.253 to 0.279) | 0.107 (0.105 to 0.112) | 0.131 (0.124 to 0.137) |
| then click 3, 2001 | 0.244 (0.241 to 0.252) | 0.208 (0.205 to 0.214) | 0.083 (0.080 to 0.088) | 0.095 (0.085 to 0.097) |
| asked again and again: the page without a click | 0.144 (0.140 to 0.152) | 0.998 (0.985 to 1.020) | 0.765 (0.744 to 0.782) | 1.137 (1.117 to 1.497) |
| asked again and again: click on 2020 | 0.087 (0.084 to 0.090) | 0.263 (0.255 to 0.270) | 0.100 (0.096 to 0.105) | 0.145 (0.137 to 0.180) |
| asked again and again: click on 2014 | 0.086 (0.084 to 0.097) | 0.259 (0.250 to 0.263) | 0.101 (0.095 to 0.116) | 0.136 (0.132 to 0.140) |
| asked again and again: click on 2001 | 0.075 (0.073 to 0.079) | 0.208 (0.202 to 0.211) | 0.079 (0.078 to 0.083) | 0.091 (0.089 to 0.093) |
| file on the disk | 1552 MB | 816 MB own, 1093 MB Parquet | 1093 MB | 1093 MB |
| most memory, file opened and clicked | 0.46 GB | 0.52 GB | 0.89 GB | 1.15 GB |
| most memory, data loaded and clicked | 2.40 GB | 3.04 GB | 3.44 GB | 4.03 GB |

Visuals: Cards: photographs, their size, places seen; Line: photographs month by month; Columns: photographs by month of the year and satellite; Matrix with its totals: size by satellite and category of quality; Bars: the 10 places photographed the most; Table: by camera, photographs, places seen, average cloud where it was measured; Columns: share of the photographs with less than 10 % of cloud, by month of the year; List: the 100 largest photographs.

How each answered the page and each click in memory, its fastest way: DuckDB: each, kept, kept, kept; Polars: together, kept together, kept together, kept together; DataFusion: each, kept, kept, kept.

Refused, ended or unlike BIcraft's: none.

### weather: eight visuals, the slicer is the country

| Moment | BIcraft | DuckDB | Polars | DataFusion |
|---|---:|---:|---:|---:|
| file opened from the disk, page answered | 1.779 (1.732 to 2.428) | 5.334 (4.700 to 5.613), Parquet | 4.825 (4.609 to 5.822) | 10.206 (9.587 to 13.571) |
| then click 1, Canada | 0.359 (0.355 to 0.444) | 1.092 (1.067 to 1.450), Parquet | 0.717 (0.665 to 0.724) | 1.317 (1.270 to 1.420) |
| then click 2, Australia | 0.313 (0.306 to 0.360) | 1.597 (1.549 to 1.685), Parquet | 0.994 (0.936 to 1.199) | 1.841 (1.811 to 1.961) |
| then click 3, United States | 0.918 (0.888 to 0.988) | 8.009 (6.969 to 10.861), Parquet | 4.226 (3.996 to 5.010) | 6.885 (6.718 to 8.389) |
| data loaded again (every column) | 0.953 (0.911 to 0.971) | 5.602 (5.544 to 6.155) | 4.727 (4.617 to 4.824) | 2.300 (2.271 to 2.321) |
| data loaded again, page answered | 2.225 (2.166 to 2.321) | 13.051 (12.947 to 14.372) | 7.956 (7.655 to 8.794) | 9.500 (9.207 to 10.298) |
| then click 1, Canada | 0.332 (0.319 to 0.346) | 1.248 (1.242 to 1.411) | 0.474 (0.468 to 0.485) | 0.761 (0.709 to 0.831) |
| then click 2, Australia | 0.303 (0.293 to 0.303) | 1.525 (1.466 to 1.731) | 0.607 (0.596 to 0.626) | 1.172 (1.115 to 1.204) |
| then click 3, United States | 0.832 (0.823 to 0.866) | 8.222 (7.982 to 8.813) | 2.351 (2.259 to 4.695) | 5.422 (4.844 to 5.735) |
| asked again and again: the page without a click | 0.623 (0.608 to 0.738) | 7.931 (7.377 to 9.503) | 3.056 (2.971 to 6.828) | 7.178 (6.753 to 8.733) |
| asked again and again: click on Canada | 0.332 (0.306 to 0.338) | 1.355 (1.286 to 1.875) | 0.492 (0.459 to 1.162) | 0.741 (0.698 to 0.787) |
| asked again and again: click on Australia | 0.302 (0.290 to 0.331) | 1.623 (1.534 to 2.066) | 0.627 (0.608 to 1.500) | 1.166 (1.104 to 1.241) |
| asked again and again: click on United States | 0.830 (0.817 to 0.843) | 8.214 (7.835 to 10.681) | 2.269 (2.226 to 5.242) | 4.955 (4.747 to 5.916) |
| file on the disk | 90 MB | 316 MB own, 164 MB Parquet | 164 MB | 164 MB |
| most memory, file opened and clicked | 0.38 GB | 1.88 GB | 2.21 GB | 3.66 GB |
| most memory, data loaded and clicked | 0.80 GB | 3.41 GB | 5.79 GB | 4.89 GB |

Visuals: Cards: readings, stations, days; Line: average highest temperature month by month; Bars: readings by what is measured; Matrix with its totals: readings by what is measured and quarter; Bars: the 20 stations with the most rain; Table: by code of measure, readings, lowest, highest, average; Line: stations that wrote each day; List: the 100 hottest readings that passed the checks.

How each answered the page and each click in memory, its fastest way: DuckDB: each, kept, kept, kept; Polars: together, kept together, kept together, kept together; DataFusion: each, kept, kept, kept.

Refused, ended or unlike BIcraft's: none.

## 1 thread

Seconds, added up over the lines.

| What | Rows | Lines | BIcraft | DuckDB | Polars | DataFusion | The fastest other of each line | First | Level | Behind |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| loading | 1 M | 17 | 2.18 | 4.90 | 2.40 | 2.27 | 2.20 | 8 | 3 | 6 |
| loading | real | 3 | 3.33 | 12.5 | 9.66 | 5.52 | 5.52 | 2 | 0 | 1 |
| questions | 1 M | 678 | 5.08 | 19.2 | 20.2 | 55.3 (1 at 30 s) | 15.7 | 622 | 29 | 27 |
| questions | real | 85 | 4.25 | 37.2 | 22.9 | 30.0 | 18.8 | 81 | 2 | 2 |
| lists of rows | 1 M | 58 | 0.40 | 1.90 | 0.55 | 1.34 | 0.48 | 39 | 0 | 19 |
| lists of rows | real | 5 | 0.07 | 0.49 | 0.34 | 0.94 | 0.17 | 4 | 1 | 0 |
| loading every column | 1 M | 16 | 1.06 | 2.43 | 1.28 | 1.25 | 1.12 | 5 | 8 | 3 |
| loading every column | real | 3 | 3.14 | 10.4 | 7.43 | 5.03 | 5.03 | 2 | 0 | 1 |
| first runs | 1 M | 736 | 6.80 | 22.0 | 21.7 | 56.8 (1 at 30 s) | 16.8 | 628 | 31 | 77 |
| first runs | real | 90 | 4.78 | 38.9 | 23.5 | 31.8 | 19.1 | 82 | 2 | 6 |
| a file opened cold, to the first answer | 1 M | 51 | 2.66 | 1.28 | 1.44 | 1.59 | 1.20 | 0 | 1 | 50 |
| a file opened cold, to the first answer | real | 9 | 3.17 | 1.40 | 2.20 | 1.75 | 1.33 | 2 | 0 | 7 |
| then a question on other columns | 1 M | 51 | 1.55 | 0.88 | 1.18 | 1.36 | 0.84 | 5 | 3 | 43 |
| then a question on other columns | real | 9 | 1.74 | 0.70 | 1.08 | 1.22 | 0.68 | 0 | 1 | 8 |
| the first question again | 1 M | 51 | 0.08 | 0.53 | 0.95 | 1.02 | 0.52 | 51 | 0 | 0 |
| the first question again | real | 9 | 0.05 | 1.01 | 1.92 | 1.49 | 0.95 | 9 | 0 | 0 |
| loading (composed) | 1 M | 17 | 2.31 | 4.66 | 2.46 | 2.48 | 2.30 | 7 | 1 | 9 |
| composed, a column of the query | 1 M | 147 | 2.71 | 5.12 | 5.40 | 5.89 | 4.14 | 94 | 8 | 45 |
| composed, the others | 1 M | 193 | 1.51 | 5.14 | 5.19 | 6.33 | 4.10 | 165 | 11 | 17 |
| **loading, questions and lists** | 1 M | 753 | 7.65 | 26.0 | 23.2 | 58.9 (1 at 30 s) | 18.4 | 669 | 32 | 52 |
| **loading, questions and lists** | real | 93 | 7.65 | 50.1 | 32.9 | 36.4 | 24.4 | 87 | 3 | 3 |
| a file opened cold, to the first answer, both | together | 60 | 5.83 | 2.68 | 3.64 | 3.35 | 2.52 | 2 | 1 | 57 |
| then a question on other columns, both | together | 60 | 3.29 | 1.58 | 2.26 | 2.59 | 1.52 | 5 | 4 | 51 |
| the first question again, both | together | 60 | 0.13 | 1.55 | 2.87 | 2.51 | 1.47 | 60 | 0 | 0 |
| **the same, both** | together | 846 | 15.3 | 76.1 | 56.1 | 95.3 (1 at 30 s) | 42.8 | 756 | 35 | 55 |
| the same without the lines that somebody did not finish | together | 845 | 15.3 | 75.9 | 56.0 | 65.3 | 42.7 | 755 | 35 | 55 |

| Most memory a process held, GB | Rows | BIcraft | DuckDB | Polars | DataFusion |
|---|---:|---:|---:|---:|---:|
| loading, then answering | 1 M | 0.73 (wide) | 0.82 (wide) | 1.29 (wide) | 1.21 (wide) |
| loading every column | 1 M | 0.32 | 0.34 | 0.32 | 0.46 |
| loading, then answering | real | 2.61 (scenes) | 3.55 (scenes) | 4.83 (weather) | 4.90 (scenes) |
| loading every column | real | 2.82 | 3.03 | 5.68 | 3.95 |

Questions and lists of rows: on the line in the middle, the fastest other takes 2.54 times BIcraft's time.

32 of these questions BIcraft answers from what its import made, without reading a row (counts, totals): BIcraft 0.06 s, DuckDB 2.91 s, Polars 2.69 s, DataFusion 2.86 s. They are in the totals above.

### Where BIcraft is behind, 1 thread: 321 lines, the most time lost first

| Where | What | Asked | BIcraft, ms | DuckDB, ms | Polars, ms | DataFusion, ms | Times |
|---|---|---|---:|---:|---:|---:|---:|
| weather, real | a file opened cold, to the first answer | weather 05: Four slicers together: temperatures of the third quarter of 1949 by American state | 1029 | 111 | 105 | 120 | 9.77 |
| weather, real | a file opened cold, to the first answer | weather 20: Detail rows: the 100 deepest snows of February 1949 | 850 | 39.5 | 30.7 | 62.3 | 27.69 |
| weather, real | then a question on other columns | weather 01: Cards: readings, stations, days | 602 | 99.0 | 91.5 | 109 | 6.58 |
| weather, real | then a question on other columns | weather 20: Detail rows: the 100 deepest snows of February 1949 | 435 | 107 | 94.8 | 112 | 4.58 |
| meters, 1 M | loading (composed) | loading: the columns the questions name, to the first answer | 182 | 65.5 | 43.5 | 54.5 | 4.17 |
| scenes, real | a file opened cold, to the first answer | scenes 05: Three slicers together: clear scenes of Landsat 8 since 2015, by month | 234 | 101 | 119 | 181 | 2.32 |
| captures, 1 M | a file opened cold, to the first answer | captures O3: largest rows | 213 | 82.7 | 91.7 | 87.3 | 2.58 |
| scenes, real | then a question on other columns | scenes 16: The heaviest 100 scenes | 193 | 81.6 | 118 | 168 | 2.36 |
| captures, 1 M | then a question on other columns | captures O2: list slicer | 185 | 73.9 | 86.7 | 84.7 | 2.50 |
| captures, 1 M | first runs | captures N02: by the first letters of a text | 127 | 38.5 | 16.4 | 18.9 | 7.72 |
| freight, 1 M | first runs | freight N02: by a piece between two marks | 139 | 78.0 | 78.2 | 31.0 | 4.47 |
| claims, 1 M | loading | loading: the columns the questions name, to the first answer | 242 | 228 | 224 | 135 | 1.79 |
| tasks, 1 M | first runs | tasks N01: by the first letters of a text | 122 | 38.2 | 16.4 | 17.1 | 7.46 |
| scenes, real | first runs | scenes 20: Table: average width in degrees by satellite, a sum on two columns | 186 | 212 | 85.8 | 86.6 | 2.17 |
| meters, 1 M | composed, a column of the query | meters C01: three keys; key made of a date; key of bands; a key that is a column of the query; members kept by their value; filter on the facts; conditional value; distinct count | 102 | 11.0 | 15.2 | 18.5 | 9.28 |
| claims, 1 M | composed, a column of the query | claims C09: two keys; key of bands; a key that is a column of the query; filter on the facts; groups kept by their value | 105 | 20.0 | 31.2 | 44.9 | 5.24 |
| captures, 1 M | loading (composed) | loading: the columns the questions name, to the first answer | 204 | 270 | 130 | 122 | 1.67 |
| claims, 1 M | loading (composed) | loading: the columns the questions name, to the first answer | 249 | 248 | 211 | 170 | 1.46 |
| calls, 1 M | composed, the others | calls C10: three keys; a value for each member, folded; filter on the facts; expression on each row | 117 | 38.2 | 74.5 | 57.2 | 3.06 |
| members, 1 M | loading | loading: the columns the questions name, to the first answer | 188 | 195 | 123 | 113 | 1.67 |
| captures, 1 M | a file opened cold, to the first answer | captures O1: card: sum, average, rows | 87.3 | 18.9 | 19.4 | 23.5 | 4.62 |
| members, 1 M | first runs | members N01: by the first letters of a text | 102 | 46.8 | 35.9 | 34.0 | 2.99 |
| wide, 1 M | a file opened cold, to the first answer | wide O2: list slicer | 92.2 | 37.2 | 24.8 | 45.3 | 3.72 |
| members, 1 M | questions | members N01: by the first letters of a text | 100 | 46.1 | 37.1 | 36.2 | 2.77 |
| members, 1 M | loading (composed) | loading: the columns the questions name, to the first answer | 190 | 224 | 129 | 128 | 1.48 |
| wide, 1 M | composed, a column of the query | wide C19: two keys; key made of a date; key of bands; a key that is a column of the query; a value under a condition on another; rank | 79.9 | 19.3 | 35.2 | 33.1 | 4.13 |
| wide, 1 M | composed, a column of the query | wide C14: three keys; key made of a text; a key that is a column of the query; filter on a piece of text; conditional value; expression on each row; the largest first | 94.7 | 45.2 | 66.2 | 35.9 | 2.64 |
| scenes, real | first runs | scenes 18: Table by level of processing: scenes, bytes, smallest, largest | 106 | 46.9 | 95.9 | 106 | 2.25 |
| events, 1 M | composed, a column of the query | events C18: one key; key made of a text; a key that is a column of the query; deep expression | 118 | 66.7 | 59.6 | 92.4 | 1.97 |
| members, 1 M | composed, a column of the query | members C11: one key; key made of a date; a key that is a column of the query; conditional value; the largest first | 87.0 | 43.0 | 35.8 | 32.0 | 2.72 |
| events, 1 M | a file opened cold, to the first answer | events O3: largest rows | 103 | 49.0 | 53.9 | 61.1 | 2.11 |
| sensors, 1 M | first runs | sensors N03: by the hour of a moment | 69.0 | 15.4 | 35.4 | 16.9 | 4.47 |
| events, 1 M | a file opened cold, to the first answer | events O1: card: sum, average, rows | 71.9 | 18.6 | 21.0 | 20.4 | 3.88 |
| events, 1 M | then a question on other columns | events O2: list slicer | 83.7 | 30.8 | 51.0 | 54.8 | 2.72 |
| members, 1 M | composed, a column of the query | members C04: two keys; key made of a text; a key that is a column of the query; filter on the facts; filter on a piece of text; filter on a table around; groups kept by their value; the largest first | 73.3 | 22.2 | 23.3 | 30.9 | 3.29 |
| weather, real | questions | weather 27: A chosen measure: rain, high or readings, by state | 209 | 853 | 159 | 365 | 1.32 |
| weather, real | first runs | weather 27: A chosen measure: rain, high or readings, by state | 208 | 850 | 158 | 356 | 1.32 |
| scenes, real | then a question on other columns | scenes 01: Cards: scenes, bytes, places, days | 126 | 78.9 | 107 | 157 | 1.60 |
| captures, 1 M | questions | captures N02: by the first letters of a text | 62.0 | 38.2 | 15.7 | 18.0 | 3.96 |
| wide, 1 M | then a question on other columns | wide O1: card: sum, average, rows | 60.6 | 15.5 | 16.1 | 34.8 | 3.90 |
| tasks, 1 M | questions | tasks N01: by the first letters of a text | 60.5 | 39.2 | 16.0 | 17.2 | 3.79 |
| tasks, 1 M | a file opened cold, to the first answer | tasks O3: largest rows | 76.1 | 32.8 | 45.0 | 57.6 | 2.32 |
| wide, 1 M | a file opened cold, to the first answer | wide O1: card: sum, average, rows | 61.2 | 30.1 | 17.9 | 26.9 | 3.43 |
| scenes, real | a file opened cold, to the first answer | scenes 16: The heaviest 100 scenes | 361 | 317 | 633 | 592 | 1.14 |
| wide, 1 M | composed, a column of the query | wide C05: two keys; key made of a date; a key that is a column of the query; beside a total; filter on the facts; conditional value; deep expression; groups kept by their value; the largest first | 49.7 | 13.9 | 9.2 | 7.7 | 6.46 |
| ledger, 1 M | a file opened cold, to the first answer | ledger O3: largest rows | 63.9 | 25.7 | 32.6 | 30.6 | 2.49 |
| wide, 1 M | then a question on other columns | wide O3: largest rows | 51.9 | 13.7 | 13.7 | 31.6 | 3.78 |
| claims, 1 M | a file opened cold, to the first answer | claims O1: card: sum, average, rows | 62.4 | 24.8 | 29.5 | 25.4 | 2.51 |
| survey, 1 M | loading | loading: the columns the questions name, to the first answer | 113 | 185 | 125 | 75.7 | 1.49 |
| gauges, 1 M | composed, a column of the query | gauges C02: two keys; key of bands; a key that is a column of the query; filter on the facts; filter on a piece of text; the largest first | 52.0 | 18.1 | 15.1 | 15.9 | 3.46 |
| events, 1 M | loading (composed) | loading: the columns the questions name, to the first answer | 184 | 279 | 148 | 174 | 1.25 |
| events, 1 M | first runs | events N08: one identifier, added up | 39.3 | 3.2 | 5.0 | 11.3 | 12.22 |
| members, 1 M | a file opened cold, to the first answer | members O1: card: sum, average, rows | 43.1 | 7.7 | 7.4 | 9.7 | 5.82 |
| captures, 1 M | composed, a column of the query | captures C01: two keys; key of bands; a key that is a column of the query; filter on a table around; filter on a piece of text; conditional value | 49.9 | 43.3 | 14.7 | 30.4 | 3.39 |
| zones, 1 M | a file opened cold, to the first answer | zones O1: card: sum, average, rows | 54.3 | 19.1 | 20.6 | 23.5 | 2.84 |
| events, 1 M | first runs | events N03: by a text in upper case | 99.6 | 64.5 | 73.1 | 97.7 | 1.54 |
| zones, 1 M | first runs | zones 24: SUMX of a product | 43.9 | 11.0 | 12.5 | 9.8 | 4.46 |
| members, 1 M | a file opened cold, to the first answer | members O2: list slicer | 42.8 | 8.9 | 10.7 | 13.6 | 4.83 |
| tasks, 1 M | then a question on other columns | tasks O2: list slicer | 62.5 | 28.6 | 40.9 | 50.8 | 2.18 |
| wide, 1 M | a file opened cold, to the first answer | wide O3: largest rows | 106 | 73.0 | 84.9 | 121 | 1.45 |
| zones, 1 M | questions | zones 24: SUMX of a product | 41.2 | 10.6 | 11.7 | 8.7 | 4.73 |
| gauges, 1 M | composed, a column of the query | gauges C08: two keys; key of bands; a key that is a column of the query; two values together; the largest first | 45.6 | 13.1 | 20.2 | 25.6 | 3.47 |
| stock, 1 M | a file opened cold, to the first answer | stock O1: card: sum, average, rows | 42.4 | 10.2 | 15.9 | 17.2 | 4.16 |
| members, 1 M | a file opened cold, to the first answer | members O3: largest rows | 45.8 | 13.6 | 15.2 | 18.1 | 3.37 |
| claims, 1 M | a file opened cold, to the first answer | claims O2: list slicer | 46.5 | 14.6 | 25.8 | 27.0 | 3.17 |
| orders, 1 M | a file opened cold, to the first answer | orders O2: list slicer | 50.0 | 18.7 | 24.7 | 30.5 | 2.68 |
| freight, 1 M | a file opened cold, to the first answer | freight O3: largest rows | 81.5 | 50.4 | 62.5 | 60.4 | 1.62 |
| sensors, 1 M | then a question on other columns | sensors O2: list slicer | 41.9 | 12.5 | 28.6 | 24.8 | 3.34 |
| captures, 1 M | first runs | captures 01: two ranges, a box on a map | 32.5 | 6.3 | 4.8 | 10.1 | 6.75 |
| survey, 1 M | a file opened cold, to the first answer | survey O2: list slicer | 53.6 | 26.2 | 32.4 | 31.4 | 2.05 |
| ledger, 1 M | a file opened cold, to the first answer | ledger O1: card: sum, average, rows | 38.0 | 10.6 | 12.2 | 13.0 | 3.60 |
| survey, 1 M | a file opened cold, to the first answer | survey O3: largest rows | 59.0 | 31.8 | 36.9 | 31.9 | 1.86 |
| stock, 1 M | a file opened cold, to the first answer | stock O2: list slicer | 45.3 | 18.0 | 19.5 | 29.0 | 2.51 |
| sensors, 1 M | composed, a column of the query | sensors C09: two keys; key of bands; a key that is a column of the query; filter on the facts; members kept by their value; distinct count | 43.2 | 16.3 | 24.4 | 16.0 | 2.70 |
| calls, 1 M | a file opened cold, to the first answer | calls O1: card: sum, average, rows | 37.6 | 10.9 | 14.8 | 12.8 | 3.44 |
| captures, 1 M | first runs | captures N08: one identifier, its rows | 29.3 | 2.8 | 4.4 | 6.3 | 10.43 |
| captures, 1 M | composed, a column of the query | captures C02: two keys; key of bands; a key that is a column of the query; beside a total; filter on a table around; the largest first | 48.6 | 23.6 | 22.4 | 33.2 | 2.17 |
| tasks, 1 M | a file opened cold, to the first answer | tasks O1: card: sum, average, rows | 33.9 | 8.0 | 13.6 | 13.1 | 4.25 |
| claims, 1 M | a file opened cold, to the first answer | claims O3: largest rows | 98.1 | 75.8 | 72.2 | 72.4 | 1.36 |
| captures, 1 M | lists of rows | captures N08: one identifier, its rows | 28.5 | 2.7 | 4.9 | 6.5 | 10.75 |
| events, 1 M | first runs | events N04: by the hour of a moment | 36.3 | 10.5 | 25.0 | 13.3 | 3.44 |
| wide, 1 M | first runs | wide N07: one identifier, its rows | 29.5 | 8.6 | 3.8 | 6.9 | 7.68 |
| zones, 1 M | then a question on other columns | zones O3: largest rows | 39.1 | 13.6 | 24.2 | 33.9 | 2.87 |
| zones, 1 M | loading (composed) | loading: the columns the questions name, to the first answer | 106 | 110 | 81.1 | 97.2 | 1.31 |
| survey, 1 M | a file opened cold, to the first answer | survey O1: card: sum, average, rows | 38.4 | 17.3 | 13.3 | 15.5 | 2.89 |
| wide, 1 M | lists of rows | wide N07: one identifier, its rows | 28.6 | 8.3 | 3.7 | 6.8 | 7.78 |
| wide, 1 M | then a question on other columns | wide O2: list slicer | 71.5 | 46.7 | 74.4 | 103 | 1.53 |
| sensors, 1 M | questions | sensors N03: by the hour of a moment | 34.1 | 9.4 | 21.1 | 12.1 | 3.64 |
| claims, 1 M | first runs | claims N07: one identifier, its rows | 27.6 | 3.0 | 4.7 | 6.6 | 9.29 |
| events, 1 M | a file opened cold, to the first answer | events O2: list slicer | 34.8 | 10.8 | 10.3 | 14.7 | 3.38 |
| tasks, 1 M | first runs | tasks N06: one identifier, its rows | 26.9 | 2.7 | 4.8 | 6.7 | 10.11 |
| stock, 1 M | a file opened cold, to the first answer | stock O3: largest rows | 64.1 | 59.9 | 39.9 | 55.1 | 1.61 |
| tasks, 1 M | lists of rows | tasks N06: one identifier, its rows | 26.1 | 2.3 | 4.7 | 6.6 | 11.29 |
| claims, 1 M | lists of rows | claims N07: one identifier, its rows | 26.3 | 2.6 | 4.5 | 6.5 | 10.09 |
| sensors, 1 M | a file opened cold, to the first answer | sensors O3: largest rows | 53.7 | 30.3 | 37.5 | 32.6 | 1.77 |
| zones, 1 M | a file opened cold, to the first answer | zones O2: list slicer | 50.4 | 27.5 | 30.6 | 40.4 | 1.83 |
| freight, 1 M | first runs | freight N11: one identifier, its rows | 28.8 | 7.7 | 6.0 | 9.1 | 4.79 |
| claims, 1 M | then a question on other columns | claims O2: list slicer | 76.7 | 54.5 | 63.3 | 62.0 | 1.41 |
| freight, 1 M | lists of rows | freight N11: one identifier, its rows | 28.5 | 8.0 | 6.4 | 8.9 | 4.48 |
| freight, 1 M | a file opened cold, to the first answer | freight O2: list slicer | 43.3 | 21.5 | 24.0 | 31.1 | 2.02 |
| survey, 1 M | then a question on other columns | survey O3: largest rows | 40.6 | 18.9 | 22.0 | 21.2 | 2.14 |
| claims, 1 M | then a question on other columns | claims O3: largest rows | 30.5 | 8.9 | 19.4 | 21.9 | 3.44 |
| gauges, 1 M | a file opened cold, to the first answer | gauges O3: largest rows | 45.5 | 24.0 | 31.4 | 38.7 | 1.89 |
| orders, 1 M | a file opened cold, to the first answer | orders O3: largest rows | 47.1 | 25.8 | 30.4 | 31.4 | 1.82 |
| captures, 1 M | a file opened cold, to the first answer | captures O2: list slicer | 41.1 | 20.1 | 26.8 | 32.7 | 2.05 |
| freight, 1 M | a file opened cold, to the first answer | freight O1: card: sum, average, rows | 36.2 | 16.2 | 18.2 | 23.2 | 2.23 |
| captures, 1 M | first runs | captures 02: text looked for in an identifier | 37.1 | 22.1 | 23.6 | 17.2 | 2.16 |
| calls, 1 M | a file opened cold, to the first answer | calls O2: list slicer | 32.1 | 12.3 | 19.5 | 24.0 | 2.62 |
| gauges, 1 M | a file opened cold, to the first answer | gauges O1: card: sum, average, rows | 40.8 | 21.0 | 29.0 | 23.2 | 1.94 |
| meters, 1 M | a file opened cold, to the first answer | meters O3: largest rows | 32.8 | 17.1 | 35.9 | 13.1 | 2.50 |
| events, 1 M | lists of rows | events N09: one identifier, its rows | 21.6 | 1.9 | 2.2 | 4.6 | 11.11 |
| survey, 1 M | then a question on other columns | survey O1: card: sum, average, rows | 40.9 | 21.4 | 26.0 | 24.9 | 1.91 |
| captures, 1 M | questions | captures 01: two ranges, a box on a map | 23.8 | 6.0 | 4.5 | 10.3 | 5.32 |
| events, 1 M | first runs | events N09: one identifier, its rows | 21.4 | 2.2 | 2.4 | 4.4 | 9.68 |
| stock, 1 M | then a question on other columns | stock O1: card: sum, average, rows | 31.9 | 13.6 | 15.1 | 21.4 | 2.35 |
| stock, 1 M | then a question on other columns | stock O3: largest rows | 30.3 | 12.1 | 13.0 | 18.2 | 2.50 |
| ledger, 1 M | then a question on other columns | ledger O2: list slicer | 40.1 | 22.0 | 27.6 | 23.3 | 1.82 |
| zones, 1 M | first runs | zones N06: one identifier, its rows | 30.7 | 12.7 | 12.6 | 35.3 | 2.43 |
| sensors, 1 M | loading | loading: the columns the questions name, to the first answer | 71.6 | 100 | 53.7 | 56.2 | 1.33 |
| ledger, 1 M | a file opened cold, to the first answer | ledger O2: list slicer | 31.5 | 15.6 | 13.9 | 21.4 | 2.27 |
| sensors, 1 M | composed, a column of the query | sensors C03: two keys; key made of a text; a key that is a column of the query; filter on a table around; filter on the facts; distinct count | 22.5 | 5.1 | 5.6 | 7.7 | 4.38 |
| orders, 1 M | then a question on other columns | orders O3: largest rows | 29.4 | 12.2 | 16.6 | 19.6 | 2.40 |
| orders, 1 M | a file opened cold, to the first answer | orders O1: card: sum, average, rows | 35.3 | 18.2 | 21.6 | 22.0 | 1.94 |
| flights, real | a file opened cold, to the first answer | flights 05: Slicers on three tables: summer flights of large planes to the west, by airline | 31.3 | 14.4 | 16.1 | 31.7 | 2.18 |
| zones, 1 M | lists of rows | zones N06: one identifier, its rows | 28.7 | 12.1 | 11.8 | 33.4 | 2.43 |
| gauges, 1 M | a file opened cold, to the first answer | gauges O2: list slicer | 32.9 | 16.2 | 28.8 | 29.9 | 2.03 |
| freight, 1 M | then a question on other columns | freight O3: largest rows | 29.4 | 12.8 | 17.5 | 21.6 | 2.30 |
| events, 1 M | composed, a column of the query | events C05: one key; key of bands; a key that is a column of the query | 36.0 | 20.7 | 21.1 | 19.5 | 1.85 |
| sensors, 1 M | loading (composed) | loading: the columns the questions name, to the first answer | 68.1 | 94.1 | 51.8 | 52.2 | 1.31 |
| calls, 1 M | loading every column | loading: every column of every table | 44.3 | 61.6 | 28.2 | 35.9 | 1.57 |
| freight, 1 M | then a question on other columns | freight O2: list slicer | 58.2 | 42.1 | 55.9 | 51.1 | 1.38 |
| weather, real | then a question on other columns | weather 05: Four slicers together: temperatures of the third quarter of 1949 by American state | 40.0 | 30.4 | 24.4 | 53.8 | 1.64 |
| members, 1 M | then a question on other columns | members O2: list slicer | 19.3 | 3.9 | 8.5 | 9.9 | 5.02 |
| sensors, 1 M | a file opened cold, to the first answer | sensors O1: card: sum, average, rows | 27.8 | 12.6 | 13.7 | 15.2 | 2.20 |
| meters, 1 M | first runs | meters 10: least, largest, average | 25.0 | 14.6 | 10.0 | 13.6 | 2.50 |
| tasks, 1 M | a file opened cold, to the first answer | tasks O2: list slicer | 29.4 | 14.6 | 19.4 | 26.6 | 2.01 |
| members, 1 M | composed, a column of the query | members C14: two keys; key made of a date; a key that is a column of the query; filter on the facts; the largest first | 24.7 | 10.0 | 10.8 | 14.5 | 2.48 |
| ledger, 1 M | first runs | ledger N01: by the first letters of a text | 30.8 | 38.2 | 16.2 | 16.2 | 1.90 |
| meters, 1 M | first runs | meters 09: standard deviation | 24.4 | 9.9 | 12.5 | 12.2 | 2.48 |
| sensors, 1 M | a file opened cold, to the first answer | sensors O2: list slicer | 33.5 | 19.0 | 24.2 | 26.3 | 1.76 |
| wide, 1 M | composed, the others | wide C04: no group; a value under a condition on another; filter on the facts | 20.7 | 10.5 | 6.3 | 10.5 | 3.30 |
| gauges, 1 M | first runs | gauges 29: table of columns of many values | 39.4 | 25.1 | 32.4 | 25.9 | 1.57 |
| survey, 1 M | composed, the others | survey C15: one key; beside a total; filter on a table around; expression on each row | 31.2 | 45.8 | 17.0 | 38.2 | 1.84 |
| meters, 1 M | first runs | meters 03: matrix with its totals | 22.2 | 8.0 | 12.2 | 19.0 | 2.78 |
| calls, 1 M | composed, a column of the query | calls C17: one key; key of bands; a key that is a column of the query; filter on the facts; the largest first | 19.3 | 8.0 | 5.3 | 8.3 | 3.67 |
| calls, 1 M | first runs | calls N07: one identifier, added up | 15.4 | 1.9 | 2.3 | 4.3 | 8.13 |
| flights, real | a file opened cold, to the first answer | flights 09: Detail rows: delays of more than ten hours | 22.1 | 9.8 | 8.8 | 12.9 | 2.51 |
| meters, 1 M | a file opened cold, to the first answer | meters O1: card: sum, average, rows | 31.5 | 18.2 | 20.8 | 22.7 | 1.73 |
| survey, 1 M | composed, a column of the query | survey C08: two keys; key made of a date; a key that is a column of the query; filter on the facts; filter on a piece of text; the largest first | 16.7 | 3.6 | 13.9 | 5.4 | 4.62 |
| events, 1 M | questions | events N04: by the hour of a moment | 23.5 | 10.4 | 24.6 | 13.1 | 2.26 |
| staff, 1 M | a file opened cold, to the first answer | staff O1: card: sum, average, rows | 21.7 | 8.8 | 11.3 | 13.0 | 2.46 |
| events, 1 M | then a question on other columns | events O3: largest rows | 18.8 | 5.9 | 6.2 | 8.6 | 3.18 |
| claims, 1 M | composed, the others | claims C01: two keys; a value for each member, folded; two values together; filter on a table around; conditional value; distinct count | 22.4 | 76.3 | 9.9 | 83.0 | 2.28 |
| claims, 1 M | first runs | claims 01: text looked for in an identifier | 38.9 | 35.0 | 26.3 | 28.4 | 1.48 |
| members, 1 M | first runs | members 01: list slicer | 17.4 | 4.9 | 14.0 | 14.4 | 3.55 |
| survey, 1 M | loading every column | loading: every column of every table | 76.7 | 166 | 109 | 64.2 | 1.19 |
| captures, 1 M | then a question on other columns | captures O3: largest rows | 27.9 | 15.8 | 20.7 | 26.3 | 1.76 |
| wide, 1 M | first runs | wide N06: one identifier, added up | 15.9 | 8.9 | 4.0 | 7.1 | 4.00 |
| events, 1 M | composed, a column of the query | events C01: two keys; key of bands; a key that is a column of the query; the largest first | 40.3 | 31.6 | 28.6 | 29.6 | 1.41 |
| calls, 1 M | composed, a column of the query | calls C04: two keys; key of bands; a key that is a column of the query; filter on a table around | 19.2 | 7.6 | 8.5 | 12.8 | 2.54 |
| meters, 1 M | a file opened cold, to the first answer | meters O2: list slicer | 31.9 | 20.4 | 20.6 | 24.1 | 1.56 |
| meters, 1 M | composed, a column of the query | meters C04: two keys; a value for each member, folded; filter on a table around; distinct count; expression on each row; groups kept by their value; the largest first | 23.6 | 15.5 | 22.0 | 12.3 | 1.92 |
| calls, 1 M | a file opened cold, to the first answer | calls O3: largest rows | 38.6 | 27.5 | 35.1 | 29.6 | 1.40 |
| members, 1 M | then a question on other columns | members O3: largest rows | 13.9 | 3.0 | 5.4 | 7.0 | 4.66 |
| gauges, 1 M | first runs | gauges N07: text that does not contain | 24.8 | 13.9 | 17.1 | 18.6 | 1.79 |
| flights, real | then a question on other columns | flights 01: Cards: flights, cancelled, average delay | 19.4 | 8.6 | 11.5 | 22.9 | 2.27 |
| sensors, 1 M | composed, a column of the query | sensors C01: two keys; key of bands; a key that is a column of the query; two values together; filter on the facts; filter on a table around; conditional value; deep expression; the largest first | 16.2 | 6.6 | 5.4 | 5.7 | 2.99 |
| calls, 1 M | then a question on other columns | calls O3: largest rows | 16.5 | 5.8 | 13.3 | 14.8 | 2.82 |
| members, 1 M | first runs | members N04: one identifier, added up | 13.6 | 3.1 | 3.3 | 4.1 | 4.37 |
| gauges, 1 M | then a question on other columns | gauges O2: list slicer | 21.8 | 11.4 | 25.1 | 29.9 | 1.91 |
| calls, 1 M | loading (composed) | loading: the columns the questions name, to the first answer | 44.0 | 56.3 | 33.8 | 39.2 | 1.30 |
| staff, 1 M | composed, a column of the query | staff C19: two keys; key of bands; a key that is a column of the query; beside a total; filter on the facts; conditional value | 13.3 | 7.3 | 3.2 | 6.5 | 4.16 |
| scenes, real | questions | scenes 21: Gigabytes since January, the year before, and the growth, by month since 2013 | 58.1 | 53.0 | 48.0 | 95.0 | 1.21 |
| survey, 1 M | loading (composed) | loading: the columns the questions name, to the first answer | 96.7 | 200 | 139 | 86.9 | 1.11 |
| members, 1 M | composed, a column of the query | members C20: two keys; key of bands; a key that is a column of the query | 19.8 | 10.0 | 15.2 | 21.3 | 1.98 |
| flights, real | a file opened cold, to the first answer | flights 01: Cards: flights, cancelled, average delay | 16.9 | 9.2 | 7.3 | 11.9 | 2.31 |
| gauges, 1 M | loading | loading: the columns the questions name, to the first answer | 103 | 157 | 93.1 | 93.9 | 1.10 |
| staff, 1 M | composed, a column of the query | staff C18: three keys; key of bands; key made of a text; a key that is a column of the query; beside a total; filter on a table around; filter on the facts; groups kept by their value | 16.6 | 9.8 | 7.3 | 18.3 | 2.27 |
| sensors, 1 M | composed, a column of the query | sensors C11: one key; key of bands; a key that is a column of the query; two values together; filter on the facts; distinct count; the largest first | 15.0 | 9.3 | 5.9 | 8.7 | 2.54 |
| ledger, 1 M | composed, a column of the query | ledger C07: one key; key made of a date; a key that is a column of the query; a value for each member, folded; filter on the facts | 14.3 | 6.4 | 5.2 | 8.1 | 2.74 |
| tasks, 1 M | first runs | tasks N05: one identifier, added up | 12.4 | 3.5 | 5.9 | 8.8 | 3.51 |
| staff, 1 M | a file opened cold, to the first answer | staff O2: list slicer | 24.6 | 15.8 | 27.7 | 27.6 | 1.56 |
| orders, 1 M | then a question on other columns | orders O1: card: sum, average, rows | 22.9 | 14.2 | 19.9 | 21.1 | 1.61 |
| meters, 1 M | then a question on other columns | meters O2: list slicer | 10.9 | 2.3 | 30.6 | 7.4 | 4.81 |
| calls, 1 M | then a question on other columns | calls O2: list slicer | 28.3 | 19.9 | 28.8 | 22.1 | 1.42 |
| captures, 1 M | first runs | captures N07: one identifier, added up | 12.2 | 3.8 | 6.3 | 8.4 | 3.20 |
| wide, 1 M | first runs | wide 04: by one column | 13.2 | 4.8 | 10.7 | 12.6 | 2.73 |
| freight, 1 M | then a question on other columns | freight O1: card: sum, average, rows | 24.2 | 15.9 | 20.1 | 25.0 | 1.52 |
| calls, 1 M | first runs | calls N08: one identifier, its rows | 9.4 | 1.1 | 1.1 | 2.1 | 8.47 |
| gauges, 1 M | first runs | gauges 19: standard deviation | 16.8 | 8.6 | 15.7 | 15.1 | 1.96 |
| calls, 1 M | lists of rows | calls N08: one identifier, its rows | 9.1 | 1.1 | 1.1 | 2.1 | 8.56 |
| scenes, real | first runs | scenes 16: The heaviest 100 scenes | 36.4 | 129 | 57.9 | 28.4 | 1.28 |
| survey, 1 M | then a question on other columns | survey O2: list slicer | 30.4 | 24.9 | 27.2 | 22.4 | 1.36 |
| flights, real | loading | loading: the columns the questions name, to the first answer | 40.8 | 76.6 | 52.2 | 32.8 | 1.24 |
| sensors, 1 M | composed, a column of the query | sensors C15: one key; key of bands; a key that is a column of the query; members kept by their value | 16.3 | 9.5 | 10.3 | 8.5 | 1.93 |
| survey, 1 M | questions | survey 23: two slicers | 13.8 | 12.9 | 6.1 | 8.9 | 2.25 |
| claims, 1 M | first runs | claims N06: one identifier, added up | 11.5 | 3.9 | 6.0 | 8.2 | 2.91 |
| orders, 1 M | then a question on other columns | orders O2: list slicer | 25.8 | 18.3 | 23.4 | 20.3 | 1.41 |
| ledger, 1 M | first runs | ledger N07: one identifier, its rows | 9.6 | 2.2 | 2.9 | 4.1 | 4.45 |
| meters, 1 M | then a question on other columns | meters O1: card: sum, average, rows | 22.2 | 14.7 | 16.4 | 29.5 | 1.51 |
| events, 1 M | questions | events N03: by a text in upper case | 70.0 | 62.6 | 69.6 | 71.4 | 1.12 |
| stock, 1 M | then a question on other columns | stock O2: list slicer | 37.1 | 54.9 | 29.7 | 44.3 | 1.25 |
| wide, 1 M | composed, the others | wide C20: one key; two values together; filter on the facts; deep expression; the largest first | 19.0 | 13.7 | 11.7 | 23.2 | 1.63 |
| meters, 1 M | loading every column | loading: every column of every table | 36.9 | 66.4 | 29.7 | 42.1 | 1.24 |
| members, 1 M | first runs | members N05: one identifier, its rows | 8.2 | 1.4 | 1.2 | 2.0 | 6.83 |
| sensors, 1 M | then a question on other columns | sensors O3: largest rows | 21.8 | 14.8 | 17.0 | 17.8 | 1.47 |
| scenes, real | first runs | scenes 21: Gigabytes since January, the year before, and the growth, by month since 2013 | 60.7 | 55.1 | 53.8 | 95.4 | 1.13 |
| ledger, 1 M | lists of rows | ledger N07: one identifier, its rows | 8.7 | 1.8 | 2.9 | 4.1 | 4.74 |
| calls, 1 M | composed, the others | calls C03: three keys; beside a total | 22.2 | 15.5 | 18.6 | 20.7 | 1.44 |
| gauges, 1 M | then a question on other columns | gauges O3: largest rows | 17.6 | 10.8 | 18.7 | 22.6 | 1.63 |
| flights, real | then a question on other columns | flights 09: Detail rows: delays of more than ten hours | 14.7 | 8.0 | 12.0 | 25.5 | 1.84 |
| members, 1 M | composed, the others | members C02: three keys; filter on a table around; conditional value; distinct count | 20.1 | 14.7 | 13.6 | 18.6 | 1.47 |
| members, 1 M | composed, the others | members C17: one key; key of many values; beside a total; filter on a table around; the largest first | 54.5 | 72.8 | 48.1 | 51.3 | 1.13 |
| survey, 1 M | first runs | survey 23: two slicers | 14.2 | 14.5 | 8.0 | 11.0 | 1.77 |
| wide, 1 M | first runs | wide 01: text looked for in an identifier | 23.8 | 39.0 | 19.9 | 17.7 | 1.35 |
| zones, 1 M | a file opened cold, to the first answer | zones O3: largest rows | 27.6 | 32.9 | 21.5 | 22.1 | 1.28 |
| members, 1 M | lists of rows | members N05: one identifier, its rows | 7.1 | 1.4 | 1.1 | 1.9 | 6.37 |
| wide, 1 M | first runs | wide N10: the three best of each group | 28.8 | 34.6 | 22.9 | 33.4 | 1.26 |
| survey, 1 M | first runs | survey 03: text looked for in an identifier | 14.2 | 18.8 | 8.3 | 10.9 | 1.71 |
| meters, 1 M | then a question on other columns | meters O3: largest rows | 20.7 | 16.2 | 15.0 | 17.8 | 1.38 |
| staff, 1 M | composed, a column of the query | staff C11: one key; key of bands; a key that is a column of the query; beside a total; filter on a table around; the largest first | 9.7 | 4.1 | 5.7 | 5.2 | 2.37 |
| zones, 1 M | first runs | zones 09: measures three deep | 11.9 | 6.5 | 10.3 | 8.6 | 1.84 |
| claims, 1 M | first runs | claims N02: by a text in upper case | 16.1 | 41.4 | 10.9 | 28.1 | 1.49 |
| stock, 1 M | composed, a column of the query | stock C14: two keys; key made of a date; a key made by GROUPBY | 12.1 | 7.0 | 8.1 | 7.5 | 1.74 |
| staff, 1 M | then a question on other columns | staff O3: largest rows | 14.4 | 9.3 | 20.1 | 19.5 | 1.54 |
| captures, 1 M | composed, a column of the query | captures C07: one key; key of bands; a key that is a column of the query; filter on a table around | 10.7 | 23.1 | 6.2 | 5.9 | 1.81 |
| freight, 1 M | first runs | freight N10: one identifier, added up | 12.3 | 9.2 | 7.5 | 11.2 | 1.64 |
| flights, real | loading every column | loading: every column of every table | 41.7 | 92.3 | 54.1 | 37.0 | 1.13 |
| zones, 1 M | composed, a column of the query | zones C14: two keys; key made of a text; a key that is a column of the query; filter on a table around; filter on the facts | 10.3 | 8.6 | 5.7 | 10.1 | 1.82 |
| meters, 1 M | loading | loading: the columns the questions name, to the first answer | 40.2 | 60.7 | 35.7 | 44.0 | 1.13 |
| calls, 1 M | composed, a column of the query | calls C20: one key; key made of a text; a key that is a column of the query; a value for each member, folded | 14.4 | 11.5 | 11.9 | 10.0 | 1.43 |
| wide, 1 M | first runs | wide 13: by four columns | 36.0 | 31.7 | 42.5 | 38.9 | 1.13 |
| tasks, 1 M | then a question on other columns | tasks O3: largest rows | 13.3 | 9.1 | 13.3 | 20.6 | 1.46 |
| gauges, 1 M | composed, a column of the query | gauges C06: one key; key made of a text; a key that is a column of the query; filter on a table around; distinct count | 9.5 | 5.3 | 6.4 | 6.0 | 1.78 |
| events, 1 M | first runs | events 03: two slicers | 10.9 | 7.4 | 6.8 | 15.3 | 1.59 |
| meters, 1 M | composed, a column of the query | meters C10: one key; key of bands; a key that is a column of the query; beside a total | 9.8 | 5.9 | 10.0 | 10.7 | 1.67 |
| ledger, 1 M | then a question on other columns | ledger O3: largest rows | 12.4 | 8.4 | 9.9 | 13.9 | 1.47 |
| sensors, 1 M | first runs | sensors 10: SUMX of a FILTER | 10.6 | 10.3 | 6.9 | 10.6 | 1.54 |
| claims, 1 M | questions | claims N02: by a text in upper case | 14.4 | 39.1 | 10.7 | 25.7 | 1.34 |
| captures, 1 M | composed, a column of the query | captures C13: two keys; key made of a date; a key that is a column of the query; two values together | 15.2 | 11.7 | 13.2 | 11.6 | 1.32 |
| meters, 1 M | lists of rows | meters 13: largest rows | 6.4 | 2.8 | 41.9 | 71.1 | 2.26 |
| meters, 1 M | first runs | meters 13: largest rows | 6.1 | 2.6 | 39.3 | 71.8 | 2.32 |
| captures, 1 M | composed, a column of the query | captures C12: two keys; key of bands; a key that is a column of the query; rank | 13.0 | 9.6 | 15.4 | 15.8 | 1.36 |
| sensors, 1 M | first runs | sensors N02: by a text in upper case | 8.1 | 6.3 | 4.8 | 6.8 | 1.68 |
| sensors, 1 M | composed, a column of the query | sensors C08: two keys; key made of a text; a key made by GROUPBY; filter on the facts; the largest first | 8.0 | 7.1 | 5.0 | 5.8 | 1.62 |
| wide, 1 M | first runs | wide 03: two slicers | 7.5 | 6.8 | 4.4 | 8.9 | 1.69 |
| wide, 1 M | composed, the others | wide C08: no group; a value for each member, folded; filter on the facts | 9.7 | 13.2 | 6.8 | 19.6 | 1.44 |
| sensors, 1 M | questions | sensors N02: by a text in upper case | 7.2 | 5.3 | 4.2 | 5.7 | 1.70 |
| gauges, 1 M | first runs | gauges 05: table by many values, largest first | 20.4 | 25.6 | 27.2 | 17.5 | 1.17 |
| members, 1 M | first runs | members 20: standard deviation | 5.9 | 3.1 | 6.1 | 4.6 | 1.92 |
| survey, 1 M | first runs | survey N05: one identifier, added up | 4.7 | 10.0 | 1.9 | 5.9 | 2.50 |
| staff, 1 M | composed, a column of the query | staff C08: one key; filter on the facts; distinct count; conditional value; groups kept by their value | 6.3 | 8.6 | 3.5 | 8.7 | 1.77 |
| events, 1 M | first runs | events 18: standard deviation | 9.9 | 7.2 | 11.4 | 19.5 | 1.38 |
| events, 1 M | then a question on other columns | events O1: card: sum, average, rows | 8.6 | 5.9 | 7.0 | 9.0 | 1.46 |
| orders, 1 M | composed, a column of the query | orders C16: one key; key made of a text; a key that is a column of the query; beside a total; filter on the facts | 5.9 | 8.2 | 3.3 | 6.4 | 1.83 |
| ledger, 1 M | first runs | ledger N03: a page deep in a ranking | 7.7 | 5.0 | 7.8 | 9.7 | 1.53 |
| flights, real | first runs | flights 08: Table by plane: flights, miles, average delay | 10.1 | 12.0 | 7.5 | 7.5 | 1.35 |
| survey, 1 M | lists of rows | survey N06: one identifier, its rows | 3.6 | 8.9 | 0.9 | 3.9 | 3.85 |
| ledger, 1 M | composed, a column of the query | ledger C16: two keys; key of bands; a key made by GROUPBY; filter on a piece of text; filter on a table around | 5.5 | 3.0 | 16.1 | 18.5 | 1.88 |
| meters, 1 M | composed, a column of the query | meters C20: one key; key made of a date; a key that is a column of the query; filter on a piece of text | 4.9 | 2.3 | 4.5 | 5.8 | 2.09 |
| members, 1 M | composed, the others | members C07: one key; filter on a piece of text; filter on the facts | 27.4 | 24.9 | 30.9 | 26.9 | 1.10 |
| captures, 1 M | then a question on other columns | captures O1: card: sum, average, rows | 17.6 | 15.1 | 19.1 | 26.2 | 1.17 |
| events, 1 M | first runs | events 01: text looked for in an identifier | 17.6 | 25.6 | 19.4 | 15.1 | 1.17 |
| wide, 1 M | first runs | wide 17: text that contains | 7.4 | 6.4 | 12.5 | 4.9 | 1.51 |
| survey, 1 M | first runs | survey N06: one identifier, its rows | 3.7 | 9.2 | 1.2 | 3.8 | 3.03 |
| sensors, 1 M | questions | sensors 10: SUMX of a FILTER | 9.6 | 7.7 | 7.2 | 8.6 | 1.32 |
| survey, 1 M | questions | survey 03: text looked for in an identifier | 9.8 | 17.3 | 7.6 | 9.9 | 1.29 |
| members, 1 M | composed, the others | members C08: one key; filter on the facts | 5.1 | 3.4 | 2.9 | 4.2 | 1.75 |
| meters, 1 M | first runs | meters N06: one identifier, its rows | 3.7 | 1.6 | 1.5 | 2.4 | 2.46 |
| meters, 1 M | lists of rows | meters N06: one identifier, its rows | 3.7 | 1.5 | 1.7 | 3.0 | 2.43 |
| staff, 1 M | then a question on other columns | staff O1: card: sum, average, rows | 12.5 | 10.4 | 22.3 | 22.9 | 1.20 |
| ledger, 1 M | questions | ledger N03: a page deep in a ranking | 7.0 | 4.9 | 7.4 | 9.9 | 1.44 |
| gauges, 1 M | composed, the others | gauges C18: one key; filter on the facts; the largest first | 6.9 | 8.3 | 4.8 | 10.5 | 1.44 |
| staff, 1 M | first runs | staff N06: one identifier, its rows | 3.2 | 1.2 | 1.1 | 2.3 | 2.91 |
| members, 1 M | questions | members 20: standard deviation | 5.3 | 3.3 | 6.0 | 4.7 | 1.63 |
| staff, 1 M | lists of rows | staff N06: one identifier, its rows | 2.9 | 0.9 | 1.0 | 2.2 | 3.13 |
| tasks, 1 M | first runs | tasks 02: text looked for in an identifier | 13.5 | 22.7 | 16.2 | 11.5 | 1.17 |
| wide, 1 M | first runs | wide N01: by a piece between two marks | 9.1 | 7.2 | 8.4 | 14.1 | 1.27 |
| captures, 1 M | questions | captures 02: text looked for in an identifier | 18.5 | 21.9 | 19.9 | 16.6 | 1.12 |
| events, 1 M | first runs | events 02: SUMX of a product | 8.7 | 6.9 | 9.6 | 17.1 | 1.27 |
| orders, 1 M | first runs | orders N06: one identifier, its rows | 2.8 | 1.8 | 1.0 | 1.7 | 2.85 |
| wide, 1 M | first runs | wide N03: by a text in upper case | 9.3 | 7.6 | 10.8 | 15.4 | 1.24 |
| wide, 1 M | first runs | wide 14: range slicer | 8.7 | 6.9 | 7.8 | 14.2 | 1.26 |
| meters, 1 M | composed, the others | meters C06: one key; filter on a piece of text; filter on the facts; conditional value | 6.6 | 4.9 | 6.3 | 6.6 | 1.36 |
| survey, 1 M | first runs | survey 09: range slicer | 5.3 | 3.6 | 4.2 | 6.3 | 1.49 |
| gauges, 1 M | then a question on other columns | gauges O1: card: sum, average, rows | 12.7 | 11.1 | 19.3 | 23.6 | 1.14 |
| sensors, 1 M | questions | sensors 04: not blank | 5.2 | 4.9 | 4.2 | 3.6 | 1.44 |
| survey, 1 M | composed, the others | survey C12: no group; filter on the facts; conditional value | 4.5 | 9.2 | 2.9 | 5.6 | 1.53 |
| sensors, 1 M | lists of rows | sensors N07: one identifier, its rows | 3.5 | 5.7 | 2.0 | 4.1 | 1.77 |
| sensors, 1 M | first runs | sensors N07: one identifier, its rows | 3.9 | 5.6 | 2.4 | 4.2 | 1.61 |
| sensors, 1 M | first runs | sensors 22: range slicer | 6.0 | 7.9 | 4.5 | 7.0 | 1.33 |
| wide, 1 M | questions | wide 14: range slicer | 8.4 | 6.9 | 7.5 | 13.3 | 1.21 |
| claims, 1 M | composed, the others | claims C15: two keys; filter on the facts; distinct count | 5.4 | 32.1 | 4.0 | 6.0 | 1.34 |
| members, 1 M | then a question on other columns | members O1: card: sum, average, rows | 5.0 | 3.6 | 6.2 | 8.4 | 1.39 |
| wide, 1 M | questions | wide N01: by a piece between two marks | 7.9 | 6.5 | 7.6 | 13.2 | 1.21 |
| wide, 1 M | composed, the others | wide C16: one key; filter on the facts | 8.0 | 10.2 | 6.7 | 11.4 | 1.20 |
| stock, 1 M | lists of rows | stock N07: one identifier, its rows | 2.5 | 9.8 | 1.2 | 4.0 | 2.11 |
| calls, 1 M | composed, a column of the query | calls C06: one key; key made of a text; a key that is a column of the query; rank; filter on a table around; filter on a piece of text | 3.0 | 2.8 | 1.7 | 2.6 | 1.78 |
| wide, 1 M | composed, a column of the query | wide C06: two keys; key made of a date; a key made by GROUPBY; filter on the facts; deep expression; the largest first | 6.1 | 15.0 | 4.8 | 6.2 | 1.27 |
| stock, 1 M | first runs | stock N07: one identifier, its rows | 2.6 | 9.8 | 1.3 | 3.7 | 1.97 |
| survey, 1 M | questions | survey 09: range slicer | 4.4 | 3.2 | 4.0 | 5.5 | 1.39 |
| sensors, 1 M | first runs | sensors 04: not blank | 6.0 | 6.2 | 4.8 | 5.1 | 1.25 |
| events, 1 M | questions | events 03: two slicers | 4.5 | 6.3 | 3.3 | 10.6 | 1.36 |
| orders, 1 M | lists of rows | orders N06: one identifier, its rows | 2.1 | 1.7 | 1.0 | 1.6 | 2.16 |
| members, 1 M | first runs | members 12: rows past a number | 2.4 | 2.1 | 1.4 | 2.7 | 1.79 |
| events, 1 M | questions | events N08: one identifier, added up | 3.8 | 2.7 | 3.6 | 7.4 | 1.39 |
| gauges, 1 M | lists of rows | gauges N06: one identifier, its rows | 2.7 | 2.4 | 1.6 | 3.1 | 1.64 |
| gauges, 1 M | questions | gauges 19: standard deviation | 9.5 | 8.4 | 15.5 | 14.8 | 1.12 |
| gauges, 1 M | first runs | gauges N06: one identifier, its rows | 2.8 | 2.4 | 1.8 | 3.2 | 1.56 |
| wide, 1 M | questions | wide N03: by a text in upper case | 8.7 | 7.7 | 9.8 | 14.4 | 1.13 |
| flights, real | then a question on other columns | flights 05: Slicers on three tables: summer flights of large planes to the west, by airline | 4.7 | 3.7 | 3.8 | 5.3 | 1.26 |
| gauges, 1 M | composed, the others | gauges C05: one key; filter on the facts; filter on a table around; the largest first | 7.0 | 8.0 | 6.1 | 8.1 | 1.16 |
| sensors, 1 M | questions | sensors 22: range slicer | 4.7 | 6.7 | 3.7 | 5.7 | 1.25 |
| ledger, 1 M | composed, a column of the query | ledger C13: one key; key of bands; a key made by GROUPBY; filter on a table around; filter on a piece of text; filter on the facts; the largest first | 8.0 | 7.1 | 15.6 | 15.9 | 1.13 |
| captures, 1 M | questions | captures 18: SUMX of a FILTER | 7.1 | 6.2 | 6.2 | 7.4 | 1.15 |
| events, 1 M | questions | events 18: standard deviation | 7.6 | 6.9 | 11.0 | 18.8 | 1.11 |
| ledger, 1 M | first runs | ledger 26: text that contains | 6.4 | 15.0 | 26.2 | 5.7 | 1.12 |
| ledger, 1 M | first runs | ledger 22: SUMX of a FILTER | 5.3 | 5.7 | 4.7 | 8.9 | 1.14 |
| members, 1 M | lists of rows | members 12: rows past a number | 1.7 | 1.9 | 1.1 | 2.2 | 1.59 |
| orders, 1 M | first runs | orders N05: one identifier, added up | 3.2 | 4.0 | 2.7 | 5.2 | 1.18 |
| members, 1 M | first runs | members 08: card: sum, average, rows | 1.0 | 1.7 | 0.9 | 1.8 | 1.15 |

### Stopped, refused or answered otherwise, 1 thread

- freight, 1 M, questions, freight 28 (SUMX of a product): DuckDB: another answer; Polars: another answer
- freight, 1 M, questions, freight N09 (30 to 90 measures at once): DataFusion: stopped at 30 s
- meters, 1 M, questions, meters 27 (rank): DuckDB: another answer; Polars: another answer; DataFusion: another answer

## The questions by what they are in a report, 1 thread

Seconds, added up; the questions and the lists of rows of the totals above.

| In a report | Questions | BIcraft | DuckDB | Polars | DataFusion | First | Level | Behind |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| cards | 25 | 0.01 | 0.33 | 0.38 | 0.35 | 25 | 0 | 0 |
| charts and tables by one to four columns | 176 | 1.10 | 3.63 | 4.09 | 4.66 | 159 | 11 | 6 |
| the same under slicers | 72 | 0.38 | 1.49 | 1.34 | 2.73 | 61 | 4 | 7 |
| matrices with totals | 13 | 0.08 | 0.39 | 0.51 | 1.01 | 13 | 0 | 0 |
| last year, year to date, running totals | 52 | 0.23 | 0.44 | 0.60 | 0.58 | 50 | 2 | 0 |
| how many different customers, products…, in a chart | 20 | 0.11 | 0.81 | 0.82 | 0.88 | 19 | 1 | 0 |
| rankings and top 10 | 100 | 0.63 | 1.98 | 2.10 | 2.75 | 98 | 1 | 1 |
| shares, medians, averages of averages | 63 | 0.35 | 1.67 | 1.51 | 1.65 | 63 | 0 | 0 |
| search box | 35 | 0.31 | 0.81 | 0.73 | 0.71 | 29 | 4 | 2 |
| long tables, the first 500 rows | 34 | 0.39 | 3.08 | 3.83 | 3.95 | 34 | 0 | 0 |
| 30 to 90 measures in one table | 17 | 0.76 | 3.44 | 2.60 | 34.9 (1 at 30 s) | 16 | 1 | 0 |
| one order or customer looked up by its number | 34 | 0.26 | 0.14 | 0.10 | 0.18 | 15 | 1 | 18 |
| lists of rows | 52 | 0.19 | 1.91 | 1.32 | 1.36 | 50 | 0 | 2 |
| a group that is no column: made from a text or a time by the question itself | 43 | 0.68 | 0.95 | 0.88 | 0.84 | 29 | 4 | 10 |
| the questions written for the three real sets | 90 | 4.31 | 37.7 | 23.2 | 30.9 | 85 | 3 | 2 |

