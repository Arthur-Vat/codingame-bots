"""Area bank pilot: classify every ply of a codingame-judge bank into areas,
then draw positions per area, half where Tarleya moved, half where the top
player moved, at most one per game and area.

usage: python3 -I sample.py ALL.bank INDEX.jsonl OUT_DIR [--per 10] [--seed 20261210]
Writes OUT_DIR/candidates.tsv (every ply's areas), OUT_DIR/pilot.bank
(drawn blocks, name line suffixed by nothing; areas in pilot.tsv) and
OUT_DIR/pilot.tsv, plus OUT_DIR/miss-candidates.bank (random plies of turn
>= 5 for the teacher scan of "cuts we miss").
"""
import json
import random
import sys
from collections import defaultdict

ME = "Tarleya"


def blocks(path):
    cur = None
    for line in open(path):
        line = line.rstrip("\n")
        if line.startswith("position "):
            cur = [line]
        elif cur is not None:
            cur.append(line)
            if line == "end":
                yield cur
                cur = None


def parse(block):
    _, game, ply, turn = block[0].split()
    i = 1
    n_spots = int(block[i]); i += 1
    spots = [tuple(map(int, block[i + k].split())) for k in range(n_spots)]
    i += n_spots
    assert block[i] == "turn"; i += 1
    gold, income, ogold, oincome = (int(block[i + k]) for k in range(4)); i += 4
    rows = block[i:i + 12]; i += 12
    nb = int(block[i]); i += 1
    builds = [tuple(map(int, block[i + k].split())) for k in range(nb)]; i += nb
    nu = int(block[i]); i += 1
    units = [tuple(map(int, block[i + k].split())) for k in range(nu)]; i += nu
    played = None
    for line in block[i:]:
        if line.startswith("played "):
            played = line[len("played "):]
    return dict(game=int(game), ply=int(ply), turn=int(turn), spots=spots, gold=gold, income=income, ogold=ogold,
                rows=rows, builds=builds, units=units, played=played)


def cell(rows, x, y):
    return rows[y][x] if 0 <= x < 12 and 0 <= y < 12 else "#"


def neigh(x, y):
    return ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1))


def active(rows):
    return {(x, y) for y in range(12) for x in range(12) if rows[y][x] == "O"}


def free_land(p):
    r = p["rows"]
    return any(r[y][x] == "O" and any(cell(r, a, b) == "." for a, b in neigh(x, y))
               for y in range(12) for x in range(12))


def touching(p):
    r = p["rows"]
    return any(r[y][x] in "Oo" and any(cell(r, a, b) in "Xx" for a, b in neigh(x, y))
               for y in range(12) for x in range(12))


def mine_free(p):
    if p["gold"] < 15:
        return False
    taken = {(b[2], b[3]) for b in p["builds"]} | {(u[3], u[4]) for u in p["units"]}
    return any(cell(p["rows"], x, y) == "O" and (x, y) not in taken for x, y in p["spots"])


def main():
    bank, index, out = sys.argv[1:4]
    per = int(sys.argv[sys.argv.index("--per") + 1]) if "--per" in sys.argv else 10
    seed = int(sys.argv[sys.argv.index("--seed") + 1]) if "--seed" in sys.argv else 20261210
    names = {}
    for line in open(index):
        g = json.loads(line)
        names[g["game_id"]] = {p["seat"]: p["name"] for p in g["players"]}
    games = defaultdict(dict)
    raw = {}
    for b in blocks(bank):
        p = parse(b)
        games[p["game"]][p["ply"]] = p
        raw[(p["game"], p["ply"])] = b
    rows = []
    for game, plies in games.items():
        contact = min((p["turn"] for p in plies.values() if touching(p)), default=None)
        for ply, p in plies.items():
            mover = names.get(game, {}).get(ply % 2, "?")
            areas = []
            if p["turn"] == 1:
                areas.append("opening")
            if 5 <= p["turn"] <= 12 and free_land(p):
                areas.append("free")
            if contact is not None and abs(p["turn"] - contact) <= 2:
                areas.append("contact")
            nxt = plies.get(ply + 2)
            lost = len(active(p["rows"]) - active(nxt["rows"])) if nxt else None
            if lost is not None and lost >= 8:
                areas.append("suffer")
            if p["turn"] >= 5 and mine_free(p):
                areas.append("mines")
            rows.append((game, ply, p["turn"], mover, contact, lost, areas))
    with open(f"{out}/candidates.tsv", "w") as f:
        f.write("game\tply\tturn\tmover\tcontact\tlost_next\tareas\n")
        for r in rows:
            f.write("\t".join(map(str, r[:6])) + "\t" + ",".join(r[6]) + "\n")
    rng = random.Random(seed)
    drawn = []
    for area in ["opening", "free", "contact", "suffer", "mines"]:
        for us in (True, False):
            pool = [r for r in rows if area in r[6] and (r[3] == ME) == us]
            rng.shuffle(pool)
            seen, got = set(), 0
            for r in pool:
                if r[0] in seen:
                    continue
                seen.add(r[0]); drawn.append((area, r)); got += 1
                if got == per // 2:
                    break
            print(area, "us" if us else "top", "pool", len(pool), "drawn", got, file=sys.stderr)
    with open(f"{out}/pilot.tsv", "w") as f, open(f"{out}/pilot.bank", "w") as fb:
        f.write("area\tgame\tply\tturn\tmover\topponent\tcontact\tlost_next\n")
        written = set()
        for area, r in drawn:
            opp = names.get(r[0], {}).get(1 - r[1] % 2, "?")
            f.write(f"{area}\t{r[0]}\t{r[1]}\t{r[2]}\t{r[3]}\t{opp}\t{r[4]}\t{r[5]}\n")
            if (r[0], r[1]) not in written:
                written.add((r[0], r[1]))
                fb.write("\n".join(raw[(r[0], r[1])]) + "\n")
    # Cuts we miss: random plies of game turn >= 5, for the teacher scan.
    pool = [r for r in rows if r[2] >= 5]
    rng.shuffle(pool)
    with open(f"{out}/miss-candidates.bank", "w") as fb:
        for r in pool[:240]:
            fb.write("\n".join(raw[(r[0], r[1])]) + "\n")
    with open(f"{out}/miss-candidates.tsv", "w") as f:
        f.write("game\tply\tturn\tmover\n")
        for r in pool[:240]:
            f.write(f"{r[0]}\t{r[1]}\t{r[2]}\t{r[3]}\n")


if __name__ == "__main__":
    main()
