"""The real public data: fetched from where their owners publish them, never copied here.

  fetch WORK SET      downloads the files of weather, scenes or flights and compares them with real/checksums.json
  prepare WORK SET    the same typed Parquet files for every engine
  plan WORK SET       load.json and every.json, the commands by which BIcraft imports the columns asked for and all of them;
                      asked.json, the questions with the texts of SQL of each engine
  with --sample N     one row of the largest table in N

The questions are in real/SET.txt: a title, the DAX, then one text of SQL or more for everybody (the faster one counts), or one of
its own for an engine.
"""

import argparse
import hashlib
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RIVALS = ["duckdb", "polars", "datafusion"]

S3 = "https://s3.amazonaws.com/noaa-ghcn-pds/"
SOURCES = {
    "weather": [S3 + f for f in ("csv.gz/by_year/1948.csv.gz", "csv.gz/by_year/1949.csv.gz",
                                 "ghcnd-stations.txt", "ghcnd-countries.txt", "ghcnd-states.txt")],
    "scenes": ["https://storage.googleapis.com/gcp-public-data-landsat/index.csv.gz"],
    "flights": ["https://files.pythonhosted.org/packages/source/n/nycflights13/nycflights13-0.0.3.tar.gz"],
}

CALENDAR = """SELECT CAST(d AS DATE) AS ca_dt, year(d) AS ca_yr, quarter(d) AS ca_qtr, month(d) AS ca_mon,
  year(d) * 100 + month(d) AS ca_ym, monthname(d) AS ca_month
  FROM generate_series(DATE '{0}-01-01', DATE '{1}-12-31', INTERVAL 1 DAY) AS s(d) ORDER BY d"""
CHOICE = "SELECT unnest([{}]) AS ch_name"

# the fact first; {raw} is the folder of the files, {some} the condition of a sample. `line` is the number
# of the row in the files: the rows keep their order.
TABLES = {
    "weather": {
        "Obs": """SELECT station AS ob_station, strptime(day, '%Y%m%d')::DATE AS ob_dt, element AS ob_element,
            value::BIGINT AS ob_value, m AS ob_measure, q AS ob_quality, s AS ob_source, t AS ob_time
            FROM (SELECT *, row_number() OVER () AS line FROM read_csv(['{raw}/1948.csv.gz', '{raw}/1949.csv.gz'],
            header=false, all_varchar=true, names=['station','day','element','value','m','q','s','t'])) {some}""",
        "Station": """SELECT trim(l[1:11]) AS st_station, l[1:2] AS st_country, trim(l[13:20])::DOUBLE AS st_lat,
            trim(l[22:30])::DOUBLE AS st_lon, trim(l[32:37])::DOUBLE AS st_elevation, nullif(trim(l[39:40]), '') AS st_state,
            nullif(trim(l[42:71]), '') AS st_name, nullif(trim(l[73:75]), '') AS st_gsn,
            nullif(trim(l[77:79]), '') AS st_hcn, nullif(trim(l[81:85]), '') AS st_wmo
            FROM read_csv('{raw}/ghcnd-stations.txt', header=false, columns={'l':'VARCHAR'}, delim='\x01', quote='', escape='')""",
        "Country": """SELECT l[1:2] AS co_country, trim(l[4:]) AS co_name
            FROM read_csv('{raw}/ghcnd-countries.txt', header=false, columns={'l':'VARCHAR'}, delim='\x01', quote='', escape='')""",
        "State": """SELECT l[1:2] AS sa_state, trim(l[4:]) AS sa_name
            FROM read_csv('{raw}/ghcnd-states.txt', header=false, columns={'l':'VARCHAR'}, delim='\x01', quote='', escape='')""",
        "Element": """SELECT DISTINCT element AS el_element, CASE
            WHEN element IN ('PRCP', 'MDPR', 'DAPR', 'DWPR') THEN 'Rain'
            WHEN element IN ('SNOW', 'SNWD', 'MDSF', 'DASF') THEN 'Snow'
            WHEN element IN ('TMAX', 'TMIN', 'TAVG', 'TOBS', 'MDTN', 'MDTX', 'DATN', 'DATX', 'MXPN') THEN 'Temperature'
            WHEN element LIKE 'WT%' THEN 'Weather type' ELSE 'Other' END AS el_family
            FROM read_csv(['{raw}/1948.csv.gz', '{raw}/1949.csv.gz'],
            header=false, all_varchar=true, names=['station','day','element','value','m','q','s','t']) ORDER BY 1""",
        "Calendar": CALENDAR.format(1948, 1949),
        "Choice": CHOICE.format("'Rain', 'High', 'Readings'"),
    },
    "scenes": {
        "Scenes": """SELECT SCENE_ID AS sc_scene, PRODUCT_ID AS sc_product, SPACECRAFT_ID AS sc_craft,
            SENSOR_ID AS sc_sensor, DATE_ACQUIRED::DATE AS sc_dt, COLLECTION_NUMBER AS sc_collection,
            COLLECTION_CATEGORY AS sc_category, left(SENSING_TIME, 26)::TIMESTAMP AS sc_sensed, DATA_TYPE AS sc_level,
            WRS_PATH::BIGINT * 1000 + WRS_ROW::BIGINT AS sc_frame, CLOUD_COVER::DOUBLE AS sc_cloud,
            NORTH_LAT::DOUBLE AS sc_north, SOUTH_LAT::DOUBLE AS sc_south, WEST_LON::DOUBLE AS sc_west,
            EAST_LON::DOUBLE AS sc_east, TOTAL_SIZE::BIGINT AS sc_bytes, BASE_URL AS sc_url
            FROM (SELECT *, row_number() OVER () AS line FROM read_csv('{raw}/index.csv.gz', all_varchar=true)) {some}""",
        "Craft": """SELECT 'LANDSAT_' || n AS cr_craft, n AS cr_number FROM generate_series(1, 8) AS s(n) WHERE n <> 6""",
        "Frame": """SELECT DISTINCT WRS_PATH::BIGINT * 1000 + WRS_ROW::BIGINT AS fr_frame, WRS_PATH::BIGINT AS fr_path,
            WRS_ROW::BIGINT AS fr_row FROM read_csv('{raw}/index.csv.gz', all_varchar=true) ORDER BY 1""",
        "Calendar": CALENDAR.format(1972, 2021),
        "Choice": CHOICE.format("'Scenes', 'Terabytes', 'Clear rate'"),
    },
    "flights": {
        "Flights": """SELECT make_date(year, month, day) AS fl_dt, dep_time AS fl_dep_time, sched_dep_time AS fl_sched_dep,
            dep_delay AS fl_dep_delay, arr_time AS fl_arr_time, sched_arr_time AS fl_sched_arr, arr_delay AS fl_arr_delay,
            carrier AS fl_carrier, flight AS fl_flight, tailnum AS fl_tailnum, origin AS fl_origin, dest AS fl_dest,
            air_time AS fl_air_time, distance AS fl_distance, hour AS fl_hour, minute AS fl_minute,
            origin || ' ' || strftime(time_hour, '%Y-%m-%d %H') AS fl_hourkey
            FROM (SELECT * REPLACE (time_hour::TIMESTAMP AS time_hour), row_number() OVER () AS line
            FROM read_csv('{raw}/flights.csv', nullstr='NA', types={'time_hour':'TIMESTAMP'})) {some}""",
        "Airlines": """SELECT carrier AS al_carrier, name AS al_name FROM read_csv('{raw}/airlines.csv')""",
        "Airports": """SELECT faa AS ap_faa, name AS ap_name, lat AS ap_lat, lon AS ap_lon, alt AS ap_alt, tz AS ap_tz,
            dst AS ap_dst, tzone AS ap_tzone FROM read_csv('{raw}/airports.csv', nullstr='NA')""",
        "Planes": """SELECT tailnum AS pl_tailnum, year AS pl_year, type AS pl_type, manufacturer AS pl_maker,
            model AS pl_model, engines AS pl_engines, seats AS pl_seats, speed AS pl_speed, engine AS pl_engine
            FROM read_csv('{raw}/planes.csv', nullstr='NA')""",
        "Weather": """SELECT origin || ' ' || strftime(time_hour, '%Y-%m-%d %H') AS we_hourkey, temp AS we_temp,
            dewp AS we_dewp, humid AS we_humid, wind_dir AS we_wind_dir, wind_speed AS we_wind, wind_gust AS we_gust,
            precip AS we_precip, pressure AS we_pressure, visib AS we_visib
            FROM read_csv('{raw}/weather.csv', nullstr='NA', types={'time_hour':'TIMESTAMP'})""",
        "Calendar": CALENDAR.format(2013, 2013),
        "Choice": CHOICE.format("'Flights', 'Miles', 'Delay'"),
    },
}

LINKS = {
    "weather": [("Obs[ob_station]", "Station[st_station]"), ("Obs[ob_element]", "Element[el_element]"),
                ("Obs[ob_dt]", "Calendar[ca_dt]"), ("Station[st_country]", "Country[co_country]"),
                ("Station[st_state]", "State[sa_state]")],
    "scenes": [("Scenes[sc_craft]", "Craft[cr_craft]"), ("Scenes[sc_frame]", "Frame[fr_frame]"),
               ("Scenes[sc_dt]", "Calendar[ca_dt]")],
    "flights": [("Flights[fl_carrier]", "Airlines[al_carrier]"), ("Flights[fl_dest]", "Airports[ap_faa]"),
                ("Flights[fl_tailnum]", "Planes[pl_tailnum]"), ("Flights[fl_hourkey]", "Weather[we_hourkey]"),
                ("Flights[fl_dt]", "Calendar[ca_dt]"), ("Flights[fl_origin]", "Airports[ap_faa]", False)],
}
KEYS = {name for links in LINKS.values() for link in links for name in
        (part.split("[")[1][:-1] for part in link[:2])}
KINDS = {"BIGINT": "Int64.Type", "INTEGER": "Int64.Type", "DOUBLE": "type number", "DATE": "type date",
         "TIMESTAMP": "type datetime", "VARCHAR": "type text"}


def digest(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while block := f.read(1 << 20):
            h.update(block)
    return h.hexdigest()


def fetch(a):
    raw = os.path.join(a.work, a.set, "raw")
    os.makedirs(raw, exist_ok=True)
    known_at = os.path.join(HERE, "real", "checksums.json")
    known = json.load(open(known_at)) if os.path.exists(known_at) else {}
    for url in SOURCES[a.set]:
        path = os.path.join(raw, url.rsplit("/", 1)[1])
        if not os.path.exists(path):
            # a client name that says nothing of who asks
            subprocess.run(["curl", "-sSfL", "-A", "Mozilla/5.0", "-o", path + ".part", url], check=True)
            os.rename(path + ".part", path)
        found = {"sha256": digest(path), "bytes": os.path.getsize(path)}
        if a.record:
            known[url] = found
        elif known.get(url) != found:
            print(f"{url}: not the file that was measured (the source updates it): {found}", file=sys.stderr)
    if a.record:
        json.dump(known, open(known_at, "w"), indent=1, sort_keys=True)
    if a.set == "flights":
        import tarfile
        import zipfile

        with tarfile.open(os.path.join(raw, "nycflights13-0.0.3.tar.gz")) as t:
            for m in t.getmembers():
                name = os.path.basename(m.name)
                if m.isfile() and "/data/" in m.name:
                    with open(os.path.join(raw, name), "wb") as out:
                        out.write(t.extractfile(m).read())
        with zipfile.ZipFile(os.path.join(raw, "flights.csv.zip")) as z:
            with open(os.path.join(raw, "flights.csv"), "wb") as out:
                out.write(z.read("flights.csv"))


def folder(a):
    return os.path.join(os.path.abspath(a.work), a.set, f"one-in-{a.sample}" if a.sample > 1 else "whole")


def quiet():
    import duckdb

    con = duckdb.connect()
    con.execute("SET enable_progress_bar = false")
    con.execute(f"SET threads = {os.cpu_count()}")
    return con


def prepare(a):
    raw = os.path.join(os.path.abspath(a.work), a.set, "raw")
    out = folder(a)
    os.makedirs(out, exist_ok=True)
    con = quiet()
    con.execute("SET preserve_insertion_order = true")
    con.execute("SET TimeZone = 'UTC'")
    tables = []
    for i, (name, sql) in enumerate(TABLES[a.set].items()):
        some = f"WHERE hash(line) % {a.sample} = 0" if a.sample > 1 else ""
        path = os.path.join(out, f"{name.lower()}.parquet")
        text = sql.replace("{raw}", raw).replace("{some}", some)
        con.execute(f"COPY ({text}) TO '{path}' (FORMAT parquet, ROW_GROUP_SIZE 1048576)")
        rows = con.execute(f"SELECT COUNT(*) FROM '{path}'").fetchone()[0]
        columns = []
        for n, t, *_ in con.execute(f"DESCRIBE SELECT * FROM '{path}'").fetchall():
            distinct, some_rows = con.execute(f"SELECT approx_count_distinct({n}), COUNT({n}) FROM '{path}'").fetchone()
            columns.append({"name": n, "type": KINDS[t], "distinct": distinct, "key": n in KEYS, "fold": False,
                            "blanks": rows - some_rows})
        tables.append({"name": name.lower(), "title": name, "rows": rows, "parts": 1, "columns": columns,
                       "bytes": os.path.getsize(path)})
        print(f"{name}: {rows} rows, {len(columns)} columns, {os.path.getsize(path)} bytes")
    json.dump(tables, open(os.path.join(out, "tables.json"), "w"), indent=1)
    read = {w for q in questions(a.set) for texts in q["sql"].values() for t in texts for w in words(t)}
    names = [c["name"] for t in tables for c in t["columns"]]
    json.dump([n for n in names if n in read], open(os.path.join(out, "columns.json"), "w"))


# --- end of what makes the files (`open-bench set` makes them again when it changes) ---


def words(text):
    return "".join(c if c.isalnum() or c == "_" else " " for c in text).split()


def imports(out, only=None):
    commands = [{"command": "model.new", "params": {"name": "real", "culture": "en-US"}}]
    for t in json.load(open(os.path.join(out, "tables.json"))):
        path = os.path.join(out, f"{t['name']}.parquet")
        m = f'let\n    Source = Parquet.Document(File.Contents("{path}"))\nin\n    Source'
        names = [c["name"] for c in t["columns"] if only is None or c["name"] in only]
        if not names:  # a table the questions do not read
            continue
        if len(names) < len(t["columns"]):
            some = ", ".join(f'"{n}"' for n in names)
            m = m.replace("\nin\n    Source", f",\n    Kept = Table.SelectColumns(Source, {{{some}}})\nin\n    Kept")
        commands.append({"command": "table.import", "params": {"name": t["title"], "m": m, "data_root": out}})
    return commands


def loading(a, only=None):
    """The commands that make the model from the files, not saved: every column, or those of `only`."""
    commands = imports(folder(a), only)
    commands.append({"command": "table.set",
                     "params": {"name": "Calendar", "data_category": "Time", "key_column": "ca_dt"}})
    for link in LINKS[a.set]:
        commands.append({"command": "relationship.add", "params": {
            "from": link[0], "to": link[1], "active": len(link) == 2, "cross_filter": "single",
            "from_cardinality": "many", "to_cardinality": "one"}})
    return commands


def plan(a):
    """What the harness in Rust reads: one place says how a real set is loaded and asked. `--names`: a file of the
    columns that other questions than its own read."""
    out = folder(a)
    tables = json.load(open(os.path.join(out, "tables.json")))
    # everybody loads the columns the questions name, in DAX or in SQL, and the keys of the relationships
    used = {"ca_dt"} | {n for link in LINKS[a.set] for part in link[:2] for n in words(part)}
    if a.names:
        used |= set(json.load(open(a.names)))
    for q in questions(a.set) if not a.names else []:
        used |= {w for text in (q["dax"], *(t for ts in q["sql"].values() for t in ts)) for w in words(text)}
    names = [c["name"] for t in tables for c in t["columns"] if c["name"] in used]
    json.dump(names, open(os.path.join(out, "columns.json"), "w"))
    json.dump(loading(a, set(names)), open(os.path.join(out, "load.json"), "w"), indent=1)
    json.dump(loading(a), open(os.path.join(out, "every.json"), "w"), indent=1)
    asked = [{"id": f"{a.set} {q['id']}", "kind": q["title"], "dax": q["dax"], "rows_read": tables[0]["rows"],
              "sql": {n: texts(q, n) for n in RIVALS}} for q in questions(a.set)]
    json.dump(asked, open(os.path.join(out, "asked.json"), "w"), indent=1)
    print(json.dumps({"dir": out, "rows": tables[0]["rows"]}))


def questions(name):
    found, at = [], None
    for line in open(os.path.join(HERE, "real", f"{name}.txt"), encoding="utf-8"):
        line = line.rstrip("\n")
        if line.startswith("## "):
            number, kind, title = line[3:].split(" | ", 2)
            found.append({"id": number, "kind": kind, "title": title, "dax": "", "sql": {}})
            at = None
        elif line.startswith("-- "):
            at = line[3:]
            if at != "dax":
                found[-1]["sql"].setdefault(at, []).append("")
        elif at == "dax":
            found[-1]["dax"] += line + "\n"
        elif at and line:
            found[-1]["sql"][at][-1] += line + " "
    return found


def texts(q, system):
    """An engine's own texts, else everybody's."""
    return q["sql"].get(system) or q["sql"]["sql"]


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("step", choices=["fetch", "prepare", "plan"])
    p.add_argument("work")
    p.add_argument("set")
    p.add_argument("--sample", type=int, default=1)
    p.add_argument("--names", help="plan: a JSON list of the columns to load")
    p.add_argument("--record", action="store_true", help="fetch: writes the checksums instead of comparing them")
    a = p.parse_args()
    {"fetch": fetch, "prepare": prepare, "plan": plan}[a.step](a)


if __name__ == "__main__":
    main()
