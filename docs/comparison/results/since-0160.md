# The version before and this one

Seconds, added up, on 4 threads: the two versions by turns, on the same machine, over the same rows. Under a tenth either way is noise here. Slower first.

| What | Measures | Before | Now | Now for 1 before |
|---|---:|---:|---:|---:|
| cards | 25 | 0.007 | 0.010 | 1.45 |
| one order or customer looked up by its number | 34 | 0.668 | 0.964 | 1.44 |
| a click on a slicer, asked again and again | 9 | 0.490 | 0.510 | 1.04 |
| the same under slicers | 72 | 0.543 | 0.554 | 1.02 |
| shares, medians, averages of averages | 64 | 0.795 | 0.810 | 1.02 |
| how many different customers, products…, in a chart | 20 | 0.338 | 0.344 | 1.02 |
| last year, year to date, running totals | 52 | 0.337 | 0.341 | 1.01 |
| rankings and top 10 | 101 | 1.160 | 1.166 | 1.01 |
| a click on a slicer, the first ones after opening | 9 | 0.650 | 0.652 | 1.00 |
| matrices with totals | 13 | 0.129 | 0.130 | 1.00 |
| questions put together at random | 340 | 1.866 | 1.868 | 1.00 |
| charts and tables by one to four columns | 177 | 2.163 | 2.156 | 1.00 |
| long tables, the first 500 rows | 34 | 0.758 | 0.755 | 1.00 |
| 30 to 90 measures in one table | 17 | 1.802 | 1.794 | 1.00 |
| lists of rows | 52 | 0.362 | 0.356 | 0.98 |
| a report's file opened from the disk, its page answered | 3 | 0.923 | 0.907 | 0.98 |
| loading, to the first answer, 1 million rows | 17 | 1.196 | 1.158 | 0.97 |
| the first time each question is asked, put together at random | 340 | 3.153 | 3.032 | 0.96 |
| the questions written for the three real sets | 90 | 1.394 | 1.316 | 0.94 |
| the first time each question is asked | 829 | 26.053 | 22.545 | 0.87 |
| a report's data loaded again, its page answered | 3 | 1.831 | 1.514 | 0.83 |
| loading, to the first answer | 20 | 8.293 | 6.756 | 0.81 |
| a group that is no column: made from a text or a time by the question itself | 43 | 2.631 | 1.610 | 0.61 |
| search box | 35 | 1.010 | 0.441 | 0.44 |

## The questions that lost the most, asked again and again

Milliseconds, the median of three processes of each version.

| Question | Before | Now |
|---|---:|---:|
| freight N11: one identifier, its rows | 2.1 | 61.0 |
| captures N08: one identifier, its rows | 2.3 | 60.7 |
| wide N07: one identifier, its rows | 2.3 | 59.2 |
| claims N07: one identifier, its rows | 2.5 | 55.5 |
| tasks N06: one identifier, its rows | 2.2 | 52.3 |
| meters N04: 30 to 90 measures at once | 44.9 | 67.4 |
| meters 10: least, largest, average | 5.0 | 27.2 |
| ledger N07: one identifier, its rows | 1.1 | 16.8 |
| scenes 18: Table by level of processing: scenes, bytes, smallest, largest | 17.3 | 30.1 |
| members N03: 30 to 90 measures at once | 72.0 | 80.2 |
| members N01: by the first letters of a text | 376.8 | 384.6 |
| scenes 26: Years in which a place was seen more than 40 times, by satellite | 31.7 | 36.6 |
| survey N06: one identifier, its rows | 1.1 | 4.7 |
| captures 09: distinct count by month | 42.0 | 45.6 |
| claims N14: rows above the average of their group | 52.3 | 55.8 |
| wide C01, 1 million rows: two keys; key made of a date; a key that is a column of the query; the largest first | 9.6 | 12.8 |

## The questions that lost the most, asked the first time

Milliseconds, the median of three processes of each version.

| Question | Before | Now |
|---|---:|---:|
| members 30: table of columns of many values | 219.5 | 460.3 |
| scenes 21: Gigabytes since January, the year before, and the growth, by month since 2013 | 21.0 | 255.7 |
| captures 27: distinct count | 0.2 | 158.0 |
| calls 05: distinct count | 0.4 | 144.2 |
| meters 09: standard deviation | 98.0 | 233.7 |
| events 13: distinct count | 1.0 | 133.2 |
| meters 10: least, largest, average | 7.6 | 124.7 |
| events 03: two slicers | 71.3 | 163.7 |
| events N05: a page deep in a list of rows | 26.6 | 114.8 |
| tasks 13: average per member | 27.6 | 114.9 |
| events N09: one identifier, its rows | 10.9 | 94.9 |
| events 05: SUMX of an IF | 14.6 | 92.9 |
| wide N07: one identifier, its rows | 43.1 | 108.9 |
| captures N08: one identifier, its rows | 5.1 | 63.3 |
| freight N11: one identifier, its rows | 2.6 | 60.1 |
| claims N07: one identifier, its rows | 2.7 | 55.9 |
