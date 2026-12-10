"""Spawning-units candidates (owner, 2026-12-10: level-1 units trained for quiet,
long-term economy moves). Turns 5-20, gold >= 10, and at least 3 quiet frontier
cells: neutral cells next to the side's active land with no enemy cell or enemy
unit within Manhattan distance 2. 10 per group (we moved / a top player moved),
at most one per game, seed 20261212; the 3-turn line then drops those with a
cut of 8+ by either side. usage: python3 -I spawn.py PILOT_DIR"""
import json, random, sys
from collections import defaultdict
import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sample import blocks, parse, cell, neigh


def enemy_near(p, x, y, d=2):
    r = p["rows"]
    eu = {(u[3], u[4]) for u in p["units"] if u[0] == 1}
    for a in range(x - d, x + d + 1):
        for b in range(y - d, y + d + 1):
            if abs(a - x) + abs(b - y) <= d and (cell(r, a, b) in "Xx" or (a, b) in eu):
                return True
    return False


def quiet_frontier(p):
    r = p["rows"]
    return [(x, y) for y in range(12) for x in range(12)
            if r[y][x] == "." and any(cell(r, a, b) == "O" for a, b in neigh(x, y)) and not enemy_near(p, x, y)]


if __name__ == "__main__":
    D = sys.argv[1]
    names = {}
    for line in open(f"{D}/data/ice-and-fire/index.jsonl"):
        g = json.loads(line); names[g["game_id"]] = {p["seat"]: p["name"] for p in g["players"]}
    pool = defaultdict(list); raw = {}
    for b in blocks(f"{D}/all.bank"):
        p = parse(b)
        if 5 <= p["turn"] <= 20 and p["gold"] >= 10 and len(quiet_frontier(p)) >= 3:
            mover = names[p["game"]][p["ply"] % 2]
            pool[mover == "Tarleya"].append((p["game"], p["ply"], p["turn"], mover)); raw[(p["game"], p["ply"])] = b
    rng = random.Random(20261212)
    out = []
    for us in (True, False):
        c = pool[us]; rng.shuffle(c); seen = set(); n = 0
        for r in c:
            if r[0] in seen: continue
            seen.add(r[0]); out.append(r); n += 1
            if n == 10: break
        print("us" if us else "top", "pool", len(pool[us]), file=sys.stderr)
    with open(f"{D}/spawn.tsv", "w") as f, open(f"{D}/spawn.bank", "w") as fb:
        f.write("game\tply\tturn\tmover\topponent\n")
        for g, ply, t, m in out:
            f.write(f"{g}\t{ply}\t{t}\t{m}\t{names[g][1 - ply % 2]}\n"); fb.write("\n".join(raw[(g, ply)]) + "\n")
