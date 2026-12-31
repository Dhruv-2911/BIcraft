"""How each of the three other engines is opened, with the settings its own documentation gives for this use.

  driver.py versions     the version of each, as JSON

BENCH_THREADS is the number of threads every one of them is given.
"""

import importlib.metadata
import json
import os
import sys

THREADS = int(os.environ.get("BENCH_THREADS") or os.cpu_count() or 1)
# read when the libraries are imported
os.environ["POLARS_MAX_THREADS"] = str(THREADS)
os.environ["OMP_NUM_THREADS"] = str(THREADS)


def peak_mb():
    with open("/proc/self/status") as f:
        for line in f:
            if line.startswith("VmHWM:"):
                return int(line.split()[1]) / 1024
    return None


class DuckDb:
    """DuckDB's tuning guide: an in-memory database is not compressed unless it is attached with
    COMPRESS, which its queries gain from; `compress=False` is what `duckdb.connect()` gives."""

    def __init__(self, compress=True):
        import duckdb

        self.con = duckdb.connect()
        self.con.execute(f"SET threads = {THREADS}")
        if compress:
            self.con.execute("ATTACH ':memory:' AS bench (COMPRESS)")
            self.con.execute("USE bench")


class DuckDbFile(DuckDb):
    """DuckDB's own database file, which holds the tables: opened as it is, nothing to load."""

    def __init__(self, path, read_only=True):
        import duckdb

        self.con = duckdb.connect(path, read_only=read_only)
        self.con.execute(f"SET threads = {THREADS}")


class DataFusion:
    """Every partition the machine has threads; filters pushed into the Parquet decoding, as the
    Python guide's configuration page sets it."""

    def __init__(self):
        from datafusion import SessionConfig, SessionContext

        config = (
            SessionConfig()
            .with_target_partitions(THREADS)
            .set("datafusion.execution.parquet.pushdown_filters", "true")
        )
        self.ctx = SessionContext(config)

    def rows(self, sql):
        return [tuple(r.values()) for b in self.ctx.sql(sql).collect() for r in b.to_pylist()]


class Polars:
    """The lazy API, as its guide recommends."""

    def __init__(self):
        import polars

        self.pl = polars


def plain(value):
    """A Python value as JSON holds it."""
    if value is None or isinstance(value, (str, int, float)):
        return value
    return value.item() if hasattr(value, "item") else float(value)


def versions():
    engines = {name: importlib.metadata.version(name) for name in ("duckdb", "polars", "datafusion", "pyarrow")}
    return {"python": sys.version.split()[0], **engines}


if __name__ == "__main__":
    print(json.dumps(versions()))
