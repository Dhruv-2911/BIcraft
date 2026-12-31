"""A report of one page, as somebody uses it: opened from the disk, clicked, its data loaded again; four engines by turns.

  whole_report.py WORK --bin bicraft-cli [--threads 4] [--rounds 5] [--only flights,scenes]
                  [--before bicraft-cli] --out FILE

WORK holds SET/whole for each real set (scripts/real.py). reports/SET.txt is the report: eight visuals, each with its DAX and the texts
of SQL that give the same rows, and three clicks on its slicer.

  opened    a new process, its file put out of the page cache: opened, the eight visuals answered (`page`), then the three clicks, each
            visual answered again for each. BIcraft opens its .pbix, DuckDB its own file or the Parquet files, whichever is faster,
            Polars and DataFusion the Parquet files
  loaded    a new process: every column of every table brought into memory from the Parquet files (`load`), the page, the three clicks
  settled   the page and the clicks again and again, everything warm, --rounds times in each of two processes: the median of each.
            One engine holds its data at a time (four do not fit in 16 GB with 45 million rows), and the order turns

--before: an earlier bicraft-cli as one more line, with a file of its own; in no comparison with the other engines.

The time of a page is from the first question sent to the last row received, the visuals one after another (or as an engine prefers, below).
The other engines have three ways to answer a page, all tried, the fastest right one counting for each engine and each moment:
`each`, a statement for each visual; `kept`, the rows of the click put in a table first, which every visual then reads; `together`, all
the visuals handed at once (Polars alone has it). Of the texts of a visual, the fastest right one counts too.
No kept answer helps anybody: BIcraft forgets its own before every page. The start of a process and the import of a library are in nobody's
time. Every answer of every engine is compared with BIcraft's; an engine whose answer differs has no time and is named.
"""

import argparse
import json
import math
import os
import re
import statistics
import subprocess
import sys
import time

import loading
import pagecache

HERE = os.path.dirname(os.path.abspath(__file__))
OTHERS = ["duckdb", "polars", "datafusion"]
OWN = ["bicraft", "before"]


def report(name):
    """{"fact", "slicer", "clicks": [name, dax, sql], "visuals": [title, dax, {engine or sql: texts}]}"""
    said, at = {"clicks": [], "visuals": []}, None
    for line in open(os.path.join(HERE, "reports", f"{name}.txt"), encoding="utf-8"):
        line = line.rstrip("\n")
        if line.startswith("## "):
            said["visuals"].append({"title": line[3:], "dax": "", "sql": {}})
        elif line.startswith("-- "):
            at = line[3:]
            if at != "dax":
                said["visuals"][-1]["sql"].setdefault(at, []).append("")
        elif line and not line.startswith("#") and not said["visuals"]:
            key, value = line.split(": ", 1)
            if key == "click":
                said["clicks"].append(dict(zip(("name", "dax", "sql"), value.split(" | "))))
            else:
                said[key] = value
        elif line and said["visuals"]:
            v = said["visuals"][-1]
            if at == "dax":
                v["dax"] += line
            else:
                v["sql"][at][-1] += line
    return said


def dax_of(visual, click):
    f = click["dax"] if click else ""
    return visual["dax"].replace("{filter,}", f + ", " if f else "").replace("{,filter}", ", " + f if f else "")


def texts_of(visual, engine, fact, click, kept=False):
    """The texts of an engine for a visual: its own, then everybody's."""
    cond = click["sql"] if click and not kept else ""
    fill = {"{fact}": "kept" if kept else fact, "{where}": f" WHERE {cond}" if cond else "", "{and}": f" AND {cond}" if cond else ""}
    out = []
    for text in visual["sql"].get(engine, []) + visual["sql"].get("sql", []):
        for k, v in fill.items():
            text = text.replace(k, v)
        out.append(text)
    return out


def read_of(said, folder):
    """The columns of the fact that some visual reads."""
    words = {w for v in said["visuals"] for texts in v["sql"].values() for t in texts for w in re.findall(r"\w+", t)}
    tables = json.load(open(os.path.join(folder, "tables.json")))
    fact = next(t for t in tables if t["name"] == said["fact"])
    return [c["name"] for c in fact["columns"] if c["name"] in words]


# --- the other engines, in a process of their own ---


def serve(name, folder, how):
    """One line of JSON a request: {"page": [texts], "keep": text or null, "together": bool} the seconds and the rows of each."""
    import unseen

    system = unseen.SYSTEMS[name]()
    print("{}", flush=True)
    sys.stdin.readline()
    t = time.perf_counter()
    tables = unseen.described(folder)
    if how == "file":
        system.again(tables, folder)
    elif how == "parquet":
        system.scanned(tables, folder)
    else:
        unseen.fill(system, folder)
    said = {"s": time.perf_counter() - t}

    def keep(sql):
        if name == "duckdb":
            system.con.execute(f"CREATE OR REPLACE TEMP TABLE kept AS {sql}")
        elif name == "polars":
            system.sql.register("kept", system.sql.execute(sql).collect().lazy())
        else:
            if system.ctx.table_exist("kept"):
                system.ctx.deregister_table("kept")
            system.ctx.register_view("kept", system.ctx.sql(sql).cache())

    def ask(texts, together):
        if together:
            import polars

            return [f.rows() for f in polars.collect_all([system.sql.execute(x) for x in texts])]
        return [system.ask(x) for x in texts]

    while True:
        said["peak_mb"] = unseen.driver.peak_mb()
        print(json.dumps(said), flush=True)
        line = sys.stdin.readline()
        if not line:
            return
        asked = json.loads(line)
        try:
            t = time.perf_counter()
            if asked["keep"]:
                keep(asked["keep"])
            answers = ask(asked["page"], asked["together"])
            said = {"s": time.perf_counter() - t}
            if asked["rows"]:
                said["rows"] = [[[unseen.plain(v) for v in r] for r in a] for a in answers]
        except Exception as e:  # reported in the answer's place
            said = {"error": f"{type(e).__name__}: {e}"[:300]}


class Other:
    def __init__(self, name, folder, threads, how):
        self.name, self.again, self.ended = name, (name, folder, threads, how), False
        env = {**os.environ, "BENCH_THREADS": str(threads)}
        self.p = subprocess.Popen([*loading.pinned(threads), sys.executable, os.path.abspath(__file__), "serve", name, folder, how],
                                  env=env, text=True, stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self.p.stdout.readline()

    def said(self):
        line = self.p.stdout.readline()
        self.ended = not line
        return json.loads(line) if line else {"error": "its process ended (for want of memory, if the system says so)"}

    def open(self):
        self.p.stdin.write("\n")
        self.p.stdin.flush()
        said = self.said()
        if "error" in said:
            raise RuntimeError(said["error"])
        return said["s"]

    def page(self, way, rows=False):
        if self.ended:  # (a text ended it: the next one has a new process)
            self.p.wait()
            self.__init__(*self.again)
            self.open()
        self.p.stdin.write(json.dumps({**way, "rows": rows}) + "\n")
        self.p.stdin.flush()
        return self.said()

    def close(self):
        if not self.ended:
            self.p.stdin.close()
        self.p.wait()


# --- BIcraft ---


class Own:
    def __init__(self, binary, folder, threads, how, file):
        self.s, self.folder, self.how, self.file = loading.BIcraft(binary, threads), folder, how, file

    def open(self):
        """The file opened, or every table imported from the Parquet files."""
        t = time.perf_counter()
        if self.how == "file":
            self.s.command("file.open", {"path": os.path.join(self.folder, self.file)})
        else:
            for c in json.load(open(os.path.join(self.folder, "every.json"))):
                self.s.command(c["command"], c["params"])
        return time.perf_counter() - t

    def page(self, way, rows=False):
        self.s.command("dax.clear_cache", {})
        out, t = [], time.perf_counter()
        for dax in way["page"]:
            said = self.s.request("tools/call", {"name": "run_command", "arguments": {
                "command": "dax.evaluate", "params": {"query": dax, "max_rows": 1_000_000, "timeout_ms": 120_000}}})
            if said.get("isError"):
                return {"error": said["content"][0]["text"][:300]}
            out.append(said)
        said = {"s": time.perf_counter() - t, "peak_mb": loading.peak_mb(self.s.p.pid)}
        if rows:
            said["rows"] = [rows_of(x["structuredContent"]["results"][0]) for x in out]
        return said

    def close(self):
        self.s.p.stdin.close()
        self.s.p.wait()


def rows_of(result):
    names = [c["name"] if isinstance(c, dict) else c for c in result["columns"]]
    return [[r.get(n) for n in names] if isinstance(r, dict) else r for r in result["rows"]]


def saved(programs, folder, threads):
    """The report's files, made once: DuckDB's own is made by unseen.py."""
    for name, binary in programs.items():
        path = os.path.join(folder, f"{name}.pbix")
        if not os.path.exists(path):
            s = Own(binary, folder, threads, "memory", None)
            s.open()
            s.s.command("file.save_as", {"path": path})
            s.close()
    if not os.path.exists(os.path.join(folder, "bench.duckdb")):
        subprocess.run([sys.executable, os.path.join(HERE, "unseen.py"), "file", folder], check=True, stdout=subprocess.DEVNULL,
                       env={**os.environ, "BENCH_THREADS": str(threads)})


# --- the answers ---


def differs(a, b):
    """Where two answers of a visual differ, or None: the rows whatever their order, numbers to one part in a thousand million."""
    number = lambda v: isinstance(v, (int, float)) and not isinstance(v, bool)
    plain = lambda v: int(v) if isinstance(v, bool) else v
    # (a sum of nothing is a blank in DAX, 0 where SQL counts)
    key = lambda r: [(v is not None, number(v), round(v, 3) if number(v) else str(v)) for v in r]
    a, b = (sorted(([plain(v) for v in r] for r in x), key=key) for x in (a, b))
    if len(a) != len(b):
        return f"{len(a)} rows and {len(b)}"
    for x, y in zip(a, b):
        for v, w in zip(x, y):
            if not (v == w or (number(v) and number(w) and math.isclose(v, w, rel_tol=1e-9, abs_tol=1e-9))):
                return f"{x} and {y}"
    return None


# --- the ways of an engine to answer a page ---


def ways(said, engine, click, columns, texts=None):
    """{name: way}, the texts of each visual being those chosen."""
    page = lambda kept: [texts_of(v, engine, said["fact"], click, kept)[texts[i] if texts else 0] for i, v in enumerate(said["visuals"])]
    out = {"each": {"page": page(False), "keep": None, "together": False}}
    if engine == "polars":
        out["together"] = {**out["each"], "together": True}
    if click:
        out["kept"] = {"page": page(True), "keep": f"SELECT {', '.join(columns)} FROM {said['fact']} WHERE {click['sql']}", "together": False}
        if engine == "polars":
            out["kept together"] = {**out["kept"], "together": True}
    return out


def chosen(s, said, click, columns, right, notes):
    """The way an engine answers the page fastest, its data warm: the texts first, then what goes around them."""
    texts = []
    for i, v in enumerate(said["visuals"]):
        times = {}
        for n, text in enumerate(texts_of(v, s.name, said["fact"], click)):
            one = {"page": [text], "keep": None, "together": False}
            first = s.page(one, rows=True)
            why = first.get("error") or differs(right[i], first["rows"][0])
            if why:
                notes.append(f"{s.name}, {click['name'] if click else 'all'}, visual {i + 1}, text {n + 1}: {why}")
                continue
            times[n] = min(s.page(one).get("s", math.inf) for _ in range(2))
        if not times:
            raise RuntimeError(f"visual {i + 1}: no text gives the answer")
        texts.append(min(times, key=times.get))
    times, all_ = {}, ways(said, s.name, click, columns, texts)
    for name, way in all_.items():
        first = s.page(way, rows=True)
        why = first.get("error") or next((d for a, b in zip(right, first["rows"]) if (d := differs(a, b))), None)
        if why:
            notes.append(f"{s.name}, {click['name'] if click else 'all'}, {name}: {why}")
            continue
        times[name] = min(s.page(way).get("s", math.inf) for _ in range(2))
    name = min(times, key=times.get)
    return {**all_[name], "way": name, "texts": texts, "tried_s": times}


def turned(names, i):
    return names[i % len(names):] + names[:i % len(names)]


def one_report(name, folder, a):
    said = report(name)
    states = [None, *said["clicks"]]
    columns = read_of(said, folder)
    programs = {"bicraft": a.bin, **({"before": a.before} if a.before else {})}
    saved(programs, folder, a.threads)
    start = lambda n, how: Own(programs[n], folder, a.threads, how, f"{n}.pbix") if n in programs else Other(n, folder, a.threads, how)
    notes, failed = [], {}

    # the right answers, and the way of each engine at each moment
    own_ways = [{"page": [dax_of(v, c) for v in said["visuals"]]} for c in states]
    right = []
    for n in programs:
        s = start(n, "memory")
        s.open()
        for i, w in enumerate(own_ways):
            r = s.page(w, rows=True)
            if "error" in r:
                raise SystemExit(f"{name}: {n}: {r['error']}")
            if n == "bicraft":
                right.append(r["rows"])
            else:
                notes += [f"{n}, moment {i}: {d}" for x, y in zip(right[i], r["rows"]) if (d := differs(x, y))]
        s.close()
    lines = [(n, how) for n in OTHERS for how in (["memory", "file", "parquet"] if n == "duckdb" else ["memory", "file"])]
    plan = {(n, how): own_ways for n in programs for how in ("memory", "file")}
    for n, how in lines:
        try:
            s = start(n, how)
            s.open()
            plan[n, how] = [chosen(s, said, c, columns, r, notes) for c, r in zip(states, right)]
            s.close()
        except RuntimeError as e:
            failed[f"{n} {how}"] = str(e)

    out = {"opened": {}, "loaded": {}, "settled": {}}
    # the files: what each opens
    parquet = [os.path.join(folder, f) for f in os.listdir(folder) if f.endswith(".parquet")]
    files = {("duckdb", "file"): [os.path.join(folder, "bench.duckdb")], **{(n, "file"): [os.path.join(folder, f"{n}.pbix")] for n in programs}}

    def through(n, how):
        s = start(n, how)
        try:
            r = {"open_s": s.open(), "moments_s": []}
            for w in plan[n, how]:
                x = s.page(w)
                if "error" in x:
                    raise RuntimeError(x["error"])
                r["moments_s"].append(x["s"])
                r["peak_mb"] = x["peak_mb"]
            return r
        finally:
            s.close()

    for part, hows in (("opened", ("file", "parquet")), ("loaded", ("memory",))):
        turns = [k for k in plan if k[1] in hows]
        for i in range(a.opens):
            for n, how in turned(turns, i):
                held = files.get((n, how), parquet) if part == "opened" else parquet
                for f in held:
                    if part == "opened":
                        pagecache.evict(f)
                    else:
                        with open(f, "rb") as x:
                            while x.read(1 << 24):
                                pass
                left = sum(pagecache.resident(f)[1] for f in held) if part == "opened" else None
                try:
                    r = through(n, how)
                except RuntimeError as e:
                    failed[f"{n} {how} {part}"] = str(e)
                    continue
                r["left_in_cache"] = left
                out[part].setdefault(f"{n} {how}", []).append(r)
    # the clicks again, everything warm, the engines by turns
    for lap in range(2):
        for n in turned([*programs, *OTHERS], lap * 2):
            if (n, "memory") not in plan:
                continue
            s = start(n, "memory")
            s.open()
            for _ in range(2):
                for w in plan[n, "memory"]:
                    s.page(w)
            if n in OWN:
                s.s.still()
            for _ in range(a.rounds):
                for m, w in enumerate(plan[n, "memory"]):
                    r = s.page(w)
                    if "error" in r:
                        failed[f"{n} settled"] = r["error"]
                        continue
                    out["settled"].setdefault(n, [[] for _ in states])[m].append(r["s"])
            s.close()
    sizes = {" ".join(k): sum(os.path.getsize(f) for f in files.get(k, parquet)) for k in plan if k[1] != "memory"}
    return {"report": name, "threads": a.threads, "moments": ["all", *(c["name"] for c in said["clicks"])], "slicer": said["slicer"],
            "visuals": [v["title"] for v in said["visuals"]], "rows_shown": [[len(v) for v in r] for r in right],
            "ways": {" ".join(k): [{x: w.get(x) for x in ("way", "texts", "tried_s", "page", "keep")} for w in v] for k, v in plan.items()},
            "disk_bytes": sizes, "failed": failed, "notes": notes, **out}


def main():
    if len(sys.argv) > 1 and sys.argv[1] == "serve":
        return serve(*sys.argv[2:])
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("data")
    p.add_argument("--bin", required=True)
    p.add_argument("--before")
    p.add_argument("--threads", type=int, default=4)
    p.add_argument("--opens", type=int, default=5)
    p.add_argument("--rounds", type=int, default=5)
    p.add_argument("--only", default="flights,scenes,weather")
    p.add_argument("--out", required=True)
    a = p.parse_args()
    results = []
    for name in a.only.split(","):
        r = one_report(name, os.path.join(os.path.abspath(a.data), name, "whole"), a)
        results.append(r)
        json.dump(results, open(a.out, "w"), indent=1)
        mid = lambda x: round(statistics.median(x), 3)
        print(name, "| opened, page:", {k: mid([x["open_s"] + x["moments_s"][0] for x in v]) for k, v in r["opened"].items()},
              "| a click:", {k: mid([statistics.median(m) for m in v[1:]]) for k, v in r["settled"].items()}, r["failed"], r["notes"], flush=True)


if __name__ == "__main__":
    main()
