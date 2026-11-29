# 0063. Fresh maps for the daily collection, and copies left out of analyses

- Status: accepted (owner, 2026-11-29)
- Date: 2026-11-29
- Supersedes: [0061](0061-daily-collection-against-zasmu.md), decision 2
- Scope: framework

## Context

ADR 0061's decision 2 had the daily batch against zasmu play 250 fixed maps, `games/ice-and-fire/codingame-seeds-250.txt`, twice a day: whatever the number of days, the test games against zasmu see those maps only. On the same map and seat, both bots often play the same game again, move for move. In the 11,581 games of the data branch on 2026-11-29, 970 (8%) repeated another game exactly, nearly all of them test games, and the 1,204 games against zasmu used by the study of level-1 units held 91 such copies on 316 maps. That study resampled single games for its intervals. Done again without the copies and resampling whole maps, its estimates moved by 0.1 point at the median, but its intervals were about 40% wider, and 53 of 806 figures changed significance, among them one reported to the owner.

The owner noticed games played several times (2026-11-29) and, asked in a form, chose to change both the collection and the analyses ("Both").

## Decision

1. **The daily batch plays the 50 maps of ADR 0057 first, then fresh random maps.** The first 50 games of a day's batch are on `games/ice-and-fire/codingame-seeds-50.txt`, in its order, so that days and releases still compare on them. The others are on maps drawn at random when the day's batch is made (`scripts/codingame.sh batch --fresh-maps`: a seed uniform below 2^53, so that it stays exact), kept in the batch file. The opponent, the number of games and ADR 0061's other decisions stay.
2. **Statistical analyses of collected games leave out exact copies and resample maps.** A game whose moves, both sides', repeat those of an earlier game is left out, and intervals come from resampling whole maps rather than single games, since games on one map are not independent.

## Consequences

- The test games against zasmu cover about 450 new maps a day, and the games one analysis reads are closer to independent.
- A map is played on only one day, apart from the 50, so comparing two releases on the same maps rests on the 50 and on ranking games.
- Intervals from collected games get wider. Figures already published from single-game resampling are corrected where they are cited, with a dated note.
- `codingame-seeds-250.txt` stays as the record of the maps ADR 0061 played.
