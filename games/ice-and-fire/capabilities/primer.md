# Primer for the models that read bank positions

What a model must know to read a position of the area bank ([areas.md](areas.md)): the rules, written from [RULES.md](../RULES.md) (Bronze and above, the rules of every league we play), and the position file the tools write. A model is given this text, the owner's guidelines ([guidelines.md](guidelines.md)) and the position file; code computes every number, so a model never counts cells or traces paths itself. Checked against RULES.md by the `rules-reviewer` agent before any model reads it; a change to this file is checked again.

## The rules

### Board and sides

- The map is 12 × 12 cells, `(x, y)`: x is the column, y the row, both 0 to 11; (0, 0) is the top-left corner. Two cells are neighbours when they share a side; diagonals are not neighbours.
- A cell is void (not part of the map), neutral, or owned by a side. Two sides: red, whose headquarters (HQ) is at (0, 0), and blue, whose HQ is at (11, 11). The map is symmetric under a half-turn: (x, y) and (11 − x, 11 − y) are both void or both not, and both mine spots or both not. Owners, units and buildings are not symmetric.
- A side's owned cell is **active** when a path of that side's own cells, neighbour to neighbour, joins it to its HQ; otherwise it is **inactive**. An inactive cell stays owned but earns nothing; a building on it stays but is inactive.

### Turns

- Red plays a whole turn, then blue; that pair is a game turn. A game lasts at most 100 game turns.
- At the start of a side's turn, in this order: its cells are marked active or inactive; its units on inactive cells die; its income is added to its gold; if its gold is then below 0, the gold becomes 0 and all its units die; its units may move again.
- Then it gives its commands, carried out one by one in the order written; a command that fails is skipped and the next is tried. Active cells are recomputed after every move and training, so a cut takes effect at once, but the units cut off die only at the start of their owner's next turn.

### Income

Each turn a side earns: +1 for each active cell, +4 for each of its mines on an active cell, minus the upkeep of each of its units on an active cell: 1 for level 1, 4 for level 2, 20 for level 3.

### Units

- **TRAIN level x y:** levels 1, 2 and 3 cost 10, 20 and 30 gold, paid at once, so later commands of the same turn see less gold. The cell must be the side's active cell or a neighbour of one, and the unit must be allowed to enter it (below). A unit trained this turn cannot move this turn.
- **MOVE id x y:** the unit moves one cell toward (x, y): among the neighbours it may enter, it goes to the one nearest to the target, if that one is strictly nearer than its own cell; otherwise it stays. If the target is a neighbour it may not enter, it does not move. Distance counts steps over non-void cells and ignores units, buildings and owners; ties between neighbours are broken in a fixed order. A unit moves once a turn, and not on the turn it was trained.
- **Entering a cell**, by moving or training, with a unit of level L, is allowed when:
  1. the cell is not an enemy active cell protected by a tower, unless L is 3;
  2. the cell does not hold an enemy tower, unless L is 3;
  3. the cell has no unit and no building, or it is not the side's own and its unit, if any, can be beaten: level 3 beats any unit, level 2 beats level 1, level 1 beats none.

  A side never enters its own cell when it holds a unit or a building. A level 1 or 2 unit cannot enter an enemy HQ protected by a tower. Entering takes the cell: a unit there dies, a mine or tower there is destroyed, and the cell becomes the side's. The attacker always survives. A unit that leaves a cell leaves it owned.
- **Protection:** an enemy cell is protected when it holds a tower, or when it is active and one of its neighbours is an active cell of the same side holding a tower.

### Buildings

- **BUILD MINE x y** and **BUILD TOWER x y** cost 15 gold each, paid at once, on the side's own active cell holding no unit and no building. A mine goes only on a mine spot; a tower never does. A mine earns +4 a turn while its cell is active.
- Mine spots are fixed for the game and symmetric; (1, 0) and (10, 11) are always mine spots.

### End of the game

- A side whose HQ cell an enemy unit enters loses at once; an HQ is never destroyed.
- After 100 game turns, each side's military power is its gold plus the training cost of its living units (10, 20 or 30 each); the higher wins. What equal military power gives on CodinGame is not known.
- At the start each side has 20 gold, its HQ cell, and blue also (11, 10); no units, no other buildings.

### What follows, for reading positions

- Cutting the narrow link of a territory makes everything beyond it inactive at once: the cells stay owned but earn nothing, the buildings there stay but count for nothing, and the units there die at the very start of their owner's next turn, before they can act. Joining those cells to the HQ again makes them active again.
- A neutral cell can be taken by any unit; an enemy cell with no unit by any unit unless a tower protects it; a cell with an enemy unit only by a higher level (level 3 beats level 3).
- Gold spent now is gone: a side that spends everything has only its next income to answer a cut with, and the cut lowers that income.

## The position file

One file per position, from the tools (written by `ice-and-fire-review`, the same renderer as its game files). Its parts, in order:

1. **Header:** the game, the ply, the game turn; the side to move (red or blue) and its HQ; the area the position was drawn for.
2. **Both sides, side by side:** gold, income, gross income (before upkeep), upkeep, active cells, inactive cells, units by level, mines, towers, free mine spots on its active land, and the Voronoi count (non-void cells nearer its active land than the enemy's; a cell at the same distance from both counts half, each count rounded down, so the two counts may add up to one less than the non-void cells).
3. **The board:** a header of x from 0 to 11, then one line per row y, two characters a cell. The first is the owner: `R` red and `B` blue for an active cell, `r` and `b` for an inactive one, a space for neutral. The second is what the cell holds: `.` nothing, `1` `2` `3` a unit of that level, `M` a mine, `T` a tower, `H` an HQ, `*` an empty mine spot (a unit standing on a mine spot shows its level instead; the mine spots list below names every spot). `##` is a void cell.
4. **Units:** one line each: side, id, level, cell, whether it can still move this turn.
5. **Buildings:** one line each: side, kind, cell, whether its cell is active.
6. **Mine spots:** one line each: its cell and its state (a red or blue mine, free on red or blue active land, free on inactive land, or neutral).
7. **Proposals and their facts**, when the file is for a choice: each proposal under a neutral name (P1, P2, ...), its commands or its goal, and the facts the tools computed for it after its 3 turns. Which tool made a proposal is never written.

A model never sees the move played in the game, the game's result, or the owner's labels.
