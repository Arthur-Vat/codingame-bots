"""Builds page/positions.json for the review page from the pilot's files.

usage: python3 -I build.py PILOT_DIR
Reads pilot.tsv, all.bank, teach.jsonl (teacher labels of pilot.bank),
miss.tsv + miss-teach.jsonl (the drawn "cuts we miss" positions and their
labels), oracle.plans.tsv, opening-suite.tsv.
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sample import blocks, parse  # noqa: E402
from spawn import enemy_near  # noqa: E402

D = sys.argv[1]


def read_tsv(path):
    if not os.path.exists(path):
        return []
    lines = [l.rstrip("\n").split("\t") for l in open(path) if not l.startswith("#")]
    head = lines[0]
    return [dict(zip(head, l)) for l in lines[1:]]


def teach(path):
    out = {}
    if os.path.exists(path):
        for line in open(path):
            j = json.loads(line)
            g, ply, _ = j["name"].split()
            out[(int(g), int(ply))] = j
    return out


def keyed(key):
    if not key:
        return []
    top = max(k["drop"] for k in key)
    out, n = [], 0
    for k in key:
        is_key = top > 0 and k["drop"] > 0 and k["drop"] >= max(1, 0.25 * top) and n < 4
        n += is_key
        out.append({"command": k["command"], "drop": k["drop"], "key": is_key})
    return out


rows = [r for r in read_tsv(f"{D}/pilot.tsv") if r["area"] not in ("suffer",)]
miss = []  # cuts we miss: labelled automatically now, not reviewed
LINE = teach(f"{D}/line.jsonl")
LINE.update(teach(f"{D}/line-spawn.jsonl"))
spawn = []
for r in read_tsv(f"{D}/spawn.tsv"):
    ln = LINE.get((int(r["game"]), int(r["ply"])))
    if ln and max(ln.get("max_cut", {}).values() or [0]) < 8:
        spawn.append(dict(r, area="spawn"))
cnt = {True: 0, False: 0}
kept = []
for r in spawn:
    us = r["mover"] == "Tarleya"
    if cnt[us] < 5:
        cnt[us] += 1; kept.append(r)
rows += kept
want = {(int(r["game"]), int(r["ply"])) for r in rows}
games = {g for g, _ in want}
# Every ply of the wanted games (for positions and the opening's turn-7 land).
plies = {}
for b in blocks(f"{D}/all.bank"):
    g = int(b[0].split()[1])
    if g in games:
        p = parse(b)
        plies[(p["game"], p["ply"])] = p
T = teach(f"{D}/teach.jsonl")
T.update(teach(f"{D}/miss-teach.jsonl"))
suite = {int(r["game_id"]): r for r in read_tsv(f"{D}/opening-suite.tsv")}
plans = {}
for r in read_tsv(f"{D}/oracle.plans.tsv"):
    plans[(r["seed"], r["seat"], r["turns"], r["goal"], r["margin"])] = r

out = []
for r in rows + [dict(m, area="miss") for m in miss]:
    g, ply = int(r["game"]), int(r["ply"])
    p = plies[(g, ply)]
    t = T.get((g, ply), {})
    rec = {
        "id": f"{g}-{ply}-{r['area']}", "area": r["area"], "game": g, "ply": ply, "turn": p["turn"],
        "seat": ply % 2, "mover": r.get("mover", "?"), "opponent": r.get("opponent", "?"),
        "gold": p["gold"], "income": p["income"], "oppGold": p["ogold"],
        "rows": p["rows"], "builds": [list(b) for b in p["builds"]],
        "units": [list(u) for u in p["units"]], "spots": [list(s) for s in p["spots"]],
        "played": p["played"],
    }
    if r["area"] == "opening":
        s = suite.get(g)
        best = None
        for turns in ("6", "8"):
            for k, v in plans.items():
                if s and k[0] == s["seed"] and k[1] == s["seat"] and k[2] == turns and k[3] == "cells":
                    best = best or {}
                    best[turns] = v
        held = plies.get((g, ply + 12))  # the same side's ply at game turn 7
        held_cells = sum(row.count("O") for row in held["rows"]) if held else None
        if best and "6" in best:
            b6 = best["6"]
            first = b6["plan"].split(" | ")[0]
            rec["key"] = [{"command": c.strip(), "drop": 0, "key": True} for c in first.split(";") if c.strip() and c.strip() != "WAIT"]
            rec["oraclePlan"] = b6["plan"]
            note = f"One of the plans with the most cells at turn 6, playing alone: {b6['cells']} cells ({'proven' if b6['proven'] == 'true' else 'not proven'})"
            if "8" in best:
                note += f"; at turn 8: {best['8']['cells']}"
            note += f". In the game this side held {held_cells} active cells at the start of turn 7." if held_cells is not None else "."
            rec["oracleNote"] = note
        rec["why"] = "Game turn 1: the opening is planned here"
    else:
        rec["key"] = keyed(t.get("key"))
        rec["today"] = t.get("today")
        rec["teacher"] = t.get("teacher")
        rec["regretToday"] = t.get("regret_today")
        rec["regretPlayed"] = t.get("regret_played")
        why = {
            "free": "Turns 5 to 12, neutral cells next to its active land",
            "contact": f"First contact at game turn {r.get('contact')}",
            "suffer": f"It lost {r.get('lost_next')} active cells by its next turn",
            "mines": f"Gold {p['gold']}, a free mine spot on its active land",
            "miss": f"The teacher's plan cuts {t.get('teacher', {}).get('cut')} cells (largest cut open: {t.get('cut_open')})",
        }
        rec["why"] = why.get(r["area"], "")
    ln = LINE.get((g, ply))
    if r["area"] in ("free", "mines", "spawn") and ln:
        rec["line"] = {k: ln.get(k) for k in ("region", "mines", "trains", "half", "max_cut", "ended")}
        if r["area"] == "mines" and ln.get("max_cut", {}).get("O", 0) >= 8:
            rec["why"] += "; the teacher's line has a hard cut on this side, so no mine is owed"
        if r["area"] == "spawn":
            rows_ = p["rows"]
            quiet = [t for t in ln.get("trains") or [] if t[0] == 1 and rows_[t[2]][t[1]] not in "Xx" and not enemy_near(p, t[1], t[2])]
            rec["line"]["eco"] = quiet
            rec["why"] = (f"Gold {p['gold']}, room to grow away from the enemy, no cut of 8+ in the teacher's 3 turns; "
                          f"the teacher trains {len(quiet)} quiet level-1 unit(s) of {len(ln.get('trains') or [])} trainings")
    out.append(rec)

os.makedirs(f"{D}/page", exist_ok=True)
with open(f"{D}/page/positions.json", "w") as f:
    f.write("[\n" + ",\n".join(json.dumps(o, separators=(",", ":")) for o in out) + "\n]\n")
print(len(out), "positions", file=sys.stderr)
