"""The three other engines, asked by `cargo xtask open-bench`.

  prepare DIR [named]   the CSV files of a drawn model (DIR/tables.json describes them) as one typed
                        Parquet file for each table; `named`: its columns have the names of the model, as a
                        user's file has, and every engine reads them as they are
  serve SYSTEM DIR      a process that keeps the tables in memory and answers JSON lines:
                        {"op": "run", "sql": S, "rows": bool} the seconds, and the answer when asked
                        {"op": "check", "sql": S, "keys": N, "rows": R, "near": [..]} (DuckDB) how
                        many rows R of a cut answer are rows of the whole one
  serve SYSTEM DIR again
                        the same over what is on the disk: DuckDB's own file, the Parquet files as
                        Polars and DataFusion scan them
  serve duckdb DIR parquet
                        DuckDB over the Parquet files, by views
  file DIR              every column of every table as DuckDB's own file: seconds, bytes, peak memory

A query's time runs from the call to its rows as Python values. Only the columns some query reads are
loaded (BIcraft too keeps in memory only those its queries read). Texts of few values are held the
way each library's documentation advises: ENUM in DuckDB, Categorical in Polars, dictionary arrays
in DataFusion; so are the keys of the relationships in Polars, whatever their number (DuckDB is
faster with its keys as texts). These forms were chosen by trying each beside the others:
BENCH_TEXT=plain keeps texts, BENCH_KEYS=plain|coded sets the keys of both, BENCH_COMPRESS=no keeps DuckDB's tables as its
default in-memory database does, BENCH_ORDER=no lets it load without the order of the rows, BENCH_WHOLE=yes puts each column of
Polars in one piece.
"""

import datetime
import decimal
import json
import os
import sys
import time

import driver  # sets the threads of the libraries before they are imported

THREADS = driver.THREADS
CODED = os.environ.get("BENCH_TEXT", "coded") == "coded"
# the model holds texts that differ by the case of these letters alone as one value
UPPER = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
# a dictionary pays when its values come back many times
REPEATED = 10


WHOLE = os.environ.get("BENCH_WHOLE", "no") == "yes"
KEYS = os.environ.get("BENCH_KEYS")  # none: the form each engine is faster with


def coded(table, column):
    if column["key"]:
        return False
    few = column["distinct"] * REPEATED <= table["rows"] and column["distinct"] <= 100_000
    return CODED and column["type"] == "type text" and few


def described(folder):
    return json.load(open(os.path.join(folder, "tables.json")))


def source(column):
    """Its name in the Parquet file: the SQL has another one when the file was made `named`."""
    return column.get("source", column["name"])


def quoted(column):
    return '"' + source(column).replace('"', '""') + '"'


def prepare(folder, named=None, arrived=None, done=None):
    """`arrived` waits for the file of a part, `done` is told when it was read."""
    import pyarrow as pa
    import pyarrow.compute as pc
    import pyarrow.csv
    import pyarrow.parquet as pq

    types = {
        "Int64.Type": pa.int64(),
        "Currency.Type": pa.decimal128(18, 4),
        "type number": pa.float64(),
        "type date": pa.date32(),
        "type datetime": pa.timestamp("us"),
        "type text": pa.string(),
        "type logical": pa.bool_(),
    }
    sizes = {}
    tables = described(folder)
    if named:
        for c in (c for t in tables for c in t["columns"]):
            c["source"] = c["title"]
        json.dump(tables, open(os.path.join(folder, "tables.json"), "w"))
    for table in tables:
        names = [source(c) for c in table["columns"]]
        fields = [(source(c), types[c["type"]]) for c in table["columns"]]
        path = os.path.join(folder, f"{table['name']}.parquet")
        with pq.ParquetWriter(path, pa.schema(fields)) as out:
            for part in range(table["parts"]):
                if arrived:
                    arrived()
                read = pyarrow.csv.open_csv(
                    os.path.join(folder, f"{table['name']}_{part}.csv"),
                    read_options=pyarrow.csv.ReadOptions(
                        column_names=names, skip_rows=1, block_size=64 << 20
                    ),
                    convert_options=pyarrow.csv.ConvertOptions(
                        column_types=dict(fields), strings_can_be_null=True, null_values=[""]
                    ),
                )
                for batch in read:
                    for i, c in enumerate(table["columns"]):
                        if c["fold"]:
                            batch = batch.set_column(i, source(c), pc.ascii_lower(batch.column(i)))
                    out.write_batch(batch)
                if done:
                    done()
        sizes[table["name"]] = os.path.getsize(path)
    return sizes


# --- end of what makes the files (`open-bench set` makes them again when it changes) ---

OWN_FILE = "bench.duckdb"  # DuckDB's


def parquet(folder, table):
    return os.path.join(folder, f"{table['name']}.parquet")


class DuckDb(driver.DuckDb):
    whole = None  # the text whose whole answer is kept

    def __init__(self):
        super().__init__(compress=os.environ.get("BENCH_COMPRESS", "yes") == "yes")
        if os.environ.get("BENCH_ORDER", "yes") != "yes":
            self.con.execute("SET preserve_insertion_order = false")

    def again(self, tables, folder):
        """Its own file, opened as it is."""
        driver.DuckDbFile.__init__(self, os.path.join(folder, OWN_FILE))

    def scanned(self, tables, folder):
        """The Parquet files, read as each question needs them."""
        for t in tables:
            names = ", ".join(f"{quoted(c)} AS {c['name']}" for c in t["columns"])
            self.con.execute(f"CREATE VIEW {t['name']} AS SELECT {names} FROM read_parquet('{parquet(folder, t)}')")

    def begin(self, tables, folder):
        # one type for every key: two types would be compared as texts
        columns = [
            f"SELECT {quoted(c)} AS k FROM read_parquet('{folder}/{t['name']}.parquet')"
            for t in tables
            for c in t["columns"]
            if c["key"] and c["type"] == "type text"
        ]
        self.keys = KEYS == "coded" and bool(columns)
        if self.keys:
            some = " UNION ".join(columns)
            self.con.execute(
                f"CREATE TYPE e_key AS ENUM (SELECT k FROM ({some}) WHERE k IS NOT NULL ORDER BY k)"
            )

    def keep(self, table, columns, path):
        fields = []
        for c in columns:
            n = c["name"]
            if coded(table, c):
                self.con.execute(
                    f"CREATE TYPE e_{n} AS ENUM (SELECT DISTINCT {quoted(c)} AS k FROM read_parquet('{path}') "
                    f"WHERE {quoted(c)} IS NOT NULL ORDER BY k)"
                )
                fields.append(f"CAST({quoted(c)} AS e_{n}) AS {n}")
            elif c["key"] and self.keys and c["type"] == "type text":
                fields.append(f"CAST({quoted(c)} AS e_key) AS {n}")
            else:
                fields.append(f"{quoted(c)} AS {n}")
        self.con.execute(
            f"CREATE TABLE {table['name']} AS SELECT {', '.join(fields)} FROM read_parquet('{path}')"
        )

    def took(self):
        """The threads the engine itself says it has."""
        return self.con.execute("SELECT current_setting('threads')").fetchone()[0]

    def ask(self, sql):
        return self.con.execute(sql).fetchall()

    def forget(self):
        """The whole answer kept for `check`, before a question is timed."""
        if self.whole is not None:
            self.con.execute("DROP TABLE whole")
            self.con.execute("DROP TABLE shown")
            self.whole = None

    def check(self, sql, keys, rows, near):
        """(rows of the whole answer, rows of `rows` that are some of them)"""
        if self.whole != sql:
            whole = sql[: sql.rindex(" ORDER BY ")]
            self.con.execute(f"CREATE OR REPLACE TEMP TABLE whole AS {whole}")
            self.described = self.con.execute("DESCRIBE whole").fetchall()
            for d in self.described:
                if d[1].startswith("ENUM"):
                    self.con.execute(f"ALTER TABLE whole ALTER {d[0]} TYPE VARCHAR")
            self.whole, self.checked = sql, {}
            self.rows = self.con.execute("SELECT COUNT(*) FROM whole").fetchone()[0]
        # an answer comes back for each text of each engine, most of them the same
        asked = json.dumps([rows, near])
        if asked not in self.checked:
            self.checked[asked] = self.among(keys, rows, near)
        return self.rows, self.checked[asked]

    def among(self, keys, rows, near):
        described = self.described
        self.con.execute("CREATE OR REPLACE TEMP TABLE shown AS SELECT * FROM whole LIMIT 0")
        marks = "(" + ", ".join("?" for _ in described) + ")"
        if rows:  # one statement: one for each row took most of the time
            values = [v for row in rows for v in row]
            self.con.execute(f"INSERT INTO shown VALUES {', '.join([marks] * len(rows))}", values)
        folded = lambda t, d: f"translate({t}.{d[0]}, '{UPPER}', '{UPPER.lower()}')" if d[1] == "VARCHAR" or "ENUM" in d[1] else f"{t}.{d[0]}"
        on = [f"{folded('w', d)} IS NOT DISTINCT FROM {folded('s', d)}" for d in described[:keys]]
        for d, e in zip(described[keys:], near):
            w, s = f"w.{d[0]}", f"s.{d[0]}"
            on.append(f"(({w} IS NULL AND {s} IS NULL) OR abs({w} - {s}) <= {e!r})")
        # (a join of the two, so that the few rows are the ones put in a hash table)
        return self.con.execute(
            f"SELECT COUNT(DISTINCT s.rowid) FROM shown AS s JOIN whole AS w ON {' AND '.join(on)}"
        ).fetchone()[0]


class DataFusion(driver.DataFusion):
    def again(self, tables, folder):
        """The Parquet files, read as each question needs them."""
        for t in tables:
            self.ctx.register_parquet("p_" + t["name"], parquet(folder, t))
            names = ", ".join(f"{quoted(c)} AS {c['name']}" for c in t["columns"])
            self.ctx.sql(f"CREATE VIEW {t['name']} AS SELECT {names} FROM p_{t['name']}")

    def begin(self, tables, folder):
        pass

    def keep(self, table, columns, path):
        # its own reader: half the memory and a third of the time of record batches made by pyarrow, for the same answers in the same time
        text = lambda c: f"arrow_cast({quoted(c)}, 'Dictionary(Int32, Utf8)')" if coded(table, c) else quoted(c)
        self.ctx.register_parquet("p_" + table["name"], path)
        names = ", ".join(f"{text(c)} AS {c['name']}" for c in columns)
        self.ctx.register_view(table["name"], self.ctx.sql(f"SELECT {names} FROM p_{table['name']}").cache())

    def took(self):
        self.ctx.sql("SET datafusion.catalog.information_schema = true")
        said = self.rows("SELECT value FROM information_schema.df_settings WHERE name = 'datafusion.execution.target_partitions'")
        return int(said[0][0])

    def ask(self, sql):
        return self.rows(sql)


class Polars(driver.Polars):
    def __init__(self):
        super().__init__()
        self.sql = self.pl.SQLContext()

    def again(self, tables, folder):
        """The Parquet files, read as each question needs them."""
        for t in tables:
            names = [self.pl.col(source(c)).alias(c["name"]) for c in t["columns"]]
            self.sql.register(t["name"], self.pl.scan_parquet(parquet(folder, t)).select(names))

    def begin(self, tables, folder):
        pass

    def keep(self, table, columns, path):
        pl = self.pl
        text_keys = KEYS != "plain" and any(c["key"] and c["type"] == "type text" for c in columns)
        few = [
            c["name"]
            for c in columns
            if coded(table, c) or (text_keys and c["key"] and c["type"] == "type text")
        ]
        frame = pl.read_parquet(path, columns=[source(c) for c in columns])
        frame = frame.select([pl.col(source(c)).alias(c["name"]) for c in columns])
        frame = frame.with_columns(pl.col(few).cast(pl.Categorical)) if few else frame
        self.sql.register(table["name"], (frame.rechunk() if WHOLE else frame).lazy())

    def took(self):
        return self.pl.thread_pool_size()

    def ask(self, sql):
        return self.sql.execute(sql).collect().rows()


SYSTEMS = {"duckdb": DuckDb, "datafusion": DataFusion, "polars": Polars}


def plain(value):
    """A value as BIcraft's answers write it."""
    if isinstance(value, datetime.datetime):
        return value.strftime("%Y-%m-%dT%H:%M:%S")
    if isinstance(value, datetime.date):
        return value.strftime("%Y-%m-%dT00:00:00")
    if isinstance(value, bool) or value is None:
        return value
    if isinstance(value, float) and value != value:
        return "NaN"
    return float(value) if isinstance(value, decimal.Decimal) else driver.plain(value)


def answer(system, asked):
    if asked["op"] == "check":
        whole, found = system.check(asked["sql"], asked["keys"], asked["rows"], asked["near"])
        return {"whole": whole, "found": found}
    if isinstance(system, DuckDb):
        system.forget()
    t = time.perf_counter()
    rows = system.ask(asked["sql"])
    out = {"s": time.perf_counter() - t}
    if asked.get("rows"):
        out["rows"] = [[plain(v) for v in row] for row in rows]
    return out


def fill(system, folder, read=None):
    """The columns of `read`, or all of them, in the engine's own tables."""
    tables = described(folder)
    system.begin(tables, folder)
    for table in tables:
        columns = [c for c in table["columns"] if read is None or c["name"] in read]
        if columns:
            system.keep(table, columns, parquet(folder, table))


def own_file(folder):
    path = os.path.join(folder, OWN_FILE)
    if os.path.exists(path):
        os.remove(path)
    system = DuckDb()
    t = time.perf_counter()
    driver.DuckDbFile.__init__(system, path, read_only=False)
    fill(system, folder)
    system.con.execute("CHECKPOINT")
    system.con.close()
    return {"s": time.perf_counter() - t, "bytes": os.path.getsize(path), "peak_mb": driver.peak_mb()}


def serve(name, folder, how="memory"):
    system = SYSTEMS[name]()
    t = time.perf_counter()
    if how == "again":
        system.again(described(folder), folder)
    elif how == "parquet":
        system.scanned(described(folder), folder)
    else:
        fill(system, folder, set(json.load(open(os.path.join(folder, "columns.json")))))
    said = {"load_s": time.perf_counter() - t, "took": {"threads": system.took(), "seen": len(os.sched_getaffinity(0))}}
    while True:
        said["peak_mb"] = driver.peak_mb()
        print(json.dumps(said), flush=True)
        line = sys.stdin.readline()
        if not line:
            return
        try:
            said = answer(system, json.loads(line))
        except Exception as e:  # reported in the answer's place
            said = {"error": f"{type(e).__name__}: {e}"[:400]}


if __name__ == "__main__":
    if sys.argv[1] == "prepare":
        print(json.dumps(prepare(*sys.argv[2:])))
    elif sys.argv[1] == "file":
        print(json.dumps(own_file(sys.argv[2])))
    else:
        serve(*sys.argv[2:])
