# v038's losses to older releases: files

The data and scripts of [the study](../2026-12-03-losses-to-older-releases.md). `v038` is E133's candidate (`games/ice-and-fire/releases/ice-and-fire-v038.rs` on its pull request's branch); its analysis build is that branch's plan bot with `--features analysis`, whose play is the same.

## Files

- `games.csv`: one row per loss of v038 (351): the game's name (`ice-and-fire-<seed>-p<pair>-<seat swap>`), the opponent, v038's seat, its class (A, B, C, C′, D, or T when v038 timed out), the turning point, the last game turn, the first decisive moment against v038 (kind and ply), what `surprise` said before it (`large miss`, `slide` or `neither`), the ply of the first large cut and whether v038's ply before it `missed` it or it was `foreseen`.
- `banks/all-<opponent>.bank`: every ply of v038 from game turn 6 in its losses (1,238, 1,252 and 3,003 positions), with the `played` plan and the opponent's `reply`, for the plan bot's `surprise`; `banks/all-<opponent>.surprise` is its output at 600 tries.
- `banks/cuts-<opponent>.bank`: v038's ply before the opponent's first large cut (72, 66 and 94 positions), with `played` and `reply`; `banks/cuts-<opponent>.surprise` is the output at 600 tries. The missed ones are the test bank for a reply model.
- `banks/slide-<opponent>.bank`: the slides' plies (268, 271 and 799 positions), with `played` only, for `judge`; `banks/slide-<opponent>-600.judge` and `-6000.judge` are its outputs at 600 and 6,000 tries.
- `scripts/`: the scripts below, in Python 3 with the standard library only. They run from a working folder that holds the records and game files, named as below.

## Pipeline

From the repository root, with the arena and the review built (`cargo build --release -p ice-and-fire-arena -p ice-and-fire-review`), the releases compiled with `CG_BIN_DIR=<bin> scripts/cg-check.sh <release>.rs`, and the time settings of `scripts/lib/evaluation.sh` (this machine's: scale 0.256, tolerance 6 ms). `S` is this folder's `scripts/`, `W` the working folder, `V038` the analysis build of v038.

```sh
target/release/ice-and-fire-arena match --bot v038=<bin>/ice-and-fire-v038 --bot v015=<bin>/ice-and-fire-v015 \
  --pairs 1000 --seed 20015 --time-scale 0.256 --time-tolerance-ms 6 --out $W/v015.jsonl --records $W/rec-v015
cd $W
python3 $S/split.py rec-v015 v015                       # loss-v015/ (every loss), win-v015/ (200 wins)
(cd loss-v015 && ice-and-fire-review games --out ../gf-v015 *.json)
(cd win-v015 && ice-and-fire-review games --out ../gw-v015 *.json)
(cd loss-v015 && ice-and-fire-review bank --all-plies --count 100000000 --out ../loss-v015.bank *.json)
python3 $S/classify.py gf-v015                          # the classes; writes gf-v015/classes.json
python3 $S/traj.py gf-v015                              # the material lead by turn, the first large cut
python3 $S/cuts2.py gf-v015 loss-v015                   # what the first large cut was made of
python3 $S/expo.py gf-v015 gw-v015                      # our largest cut and their gold, losses against wins
python3 $S/mkreply.py loss-v015.bank loss-v015 gf-v015 cuts-v015.bank
python3 $S/mkall.py loss-v015.bank loss-v015 all-v015.bank
$V038 surprise --positions cuts-v015.bank --tries 600 > cuts-v015.surprise
$V038 surprise --positions all-v015.bank --tries 600 > all-v015.surprise
python3 $S/cutsplit.py v015                             # missed and foreseen cuts
python3 $S/moments.py v015                              # what came before each decisive moment
python3 $S/slides.py                                    # the slides (all three opponents)
python3 $S/mkslides.py v015
$V038 judge --positions slide-v015.bank --tries 600 > slide-v015-600.judge
$V038 judge --positions slide-v015.bank --tries 6000 > slide-v015-6000.judge
python3 $S/judgecmp.py v015                             # 10 times the search on the slides
python3 $S/slidecmp.py v015                             # how the slides start, against wins
python3 $S/games_csv.py v015 v020 v025 > games.csv
```

The same for v020 (seed 20020) and v025 (seed 20025). `mkreply.py` and `mkall.py` read the records for the `played` and `reply` lines; `slides.py`, `moments.py`, `mkslides.py` and `slidecmp.py` import `slides.py` and read `all-<opponent>.surprise` and the game files from the working folder.

## Definitions

- A row of a game file's CSV holds the metrics at the start of its ply: an opponent's ply shows in the row after it.
- The turning point: the first game turn whose material lead (at the start of blue's ply) is −40 or less and stays below −20 to the end.
- A large cut: the review's moment, 8 cells or more taken or cut off in one ply.
- The decisive moment: the first large cut, HQ threat or debt against v038.
- Missed cut: on v038's ply before it, the real reply scored 50 or more below the expected score. Large miss (before a decisive moment): 100 or more below.
- A slide: a decisive moment with no large miss before it but an expected score of −50 or worse; it starts at v038's first ply after the last one expected at 0 or better.
