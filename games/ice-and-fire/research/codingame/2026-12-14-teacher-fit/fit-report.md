# E155: the evaluation's weights fitted to the teacher's values

Rows: {'early': 0, 'threat': 19, 'decided': 865, 'no deep step': 0, 'kept': 29116}. Games: 4973; train 23356 rows, held-out 5760. k = 0.02.

The terms rebuild the evaluation within 6 points (median 1.2; the weights round down in the bot).

Test rows (cg-1000.csv): {'early': 0, 'threat': 85, 'decided': 138, 'no deep step': 0, 'kept': 777}.

| Model | Held-out loss | Test loss | |
|---|---|---|---|
| The bot's weights, best constant | 0.03797 | 0.04298 | correlation with the teacher 0.848 |
| Today's search value, best constant | 0.02168 | 0.01774 | correlation 0.917 |
| Fit, pull 0 | 0.03584 | 0.03768 | constant 9.4 |
| Fit, pull 1e-05 | 0.03583 | 0.03822 | constant 9.4 |
| Fit, pull 3e-05 | 0.03582 | 0.03822 | constant 9.4 |
| Fit, pull 0.0001 | 0.03579 | 0.03826 | constant 9.3 |
| Fit, pull 0.0003 | 0.03579 | 0.03840 | constant 9.2 |
| Fit, pull 0.001 | 0.03584 | 0.03883 | constant 9.0 |
| Fit, pull 0.003 | 0.03604 | 0.03955 | constant 8.3 |
| Fit, pull 0.01 | 0.03656 | 0.04069 | constant 6.6 |

Chosen pull: 0.0001 (held-out loss 0.03579 against the bot's 0.03797, 5.7% less).
On the test rows, the chosen fit's loss is 0.03856 against the bot's 0.04298, 10.3% less.

| Term | Bot | w | Fitted | 25% | 50% | 100% |
|---|---|---|---|---|---|---|
| gold | 82 | 0.97 | 80 | 81 | 81 | 80 |
| income | 110 | 1.15 | 126 | 114 | 118 | 126 |
| cells | 124 | 1.41 | 175 | 137 | 149 | 175 |
| units | 86 | 1.04 | 89 | 87 | 88 | 89 |
| towers | 81 | 0.92 | 75 | 79 | 78 | 75 |
| pressure | 97 | 0.83 | 80 | 93 | 89 | 80 |
| standing | 123 | 1.00 | 123 | 123 | 123 | 123 |
| debt | 92 | 0.90 | 83 | 90 | 87 | 83 |
| shape | 96 | 0.83 | 79 | 92 | 88 | 79 |
| strong | 107 | 1.09 | 117 | 109 | 112 | 117 |
| idle | 126 | 1.32 | 167 | 136 | 146 | 167 |
| threatened | 121 | 1.08 | 130 | 123 | 126 | 130 |
| mines | 109 | 1.31 | 143 | 118 | 126 | 143 |
| wall | 88 | 1.05 | 93 | 89 | 90 | 93 |
| goal | 100 | 0.59 | 59 | 90 | 80 | 59 |
| voronoi | 100 | 1.00 | 100 | 100 | 100 | 100 |
| flank | 100 | 1.00 | 100 | 100 | 100 | 100 |

- 25%: `[81, 114, 137, 87, 79, 93, 123, 90, 92, 109, 136, 123, 118, 89, 90, 100, 100]`
- 50%: `[81, 118, 149, 88, 78, 89, 123, 87, 88, 112, 146, 126, 126, 90, 80, 100, 100]`
- 100%: `[80, 126, 175, 89, 75, 80, 123, 83, 79, 117, 167, 130, 143, 93, 59, 100, 100]`
