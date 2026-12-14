# E155: the evaluation's weights fitted to the teacher's ranking

Positions: {'one candidate': 12, 'no teacher': 0, 'all alike': 215, 'kept': 19771}; games 1999; train 15793 positions (183831 pairs at margin 20), held-out 3978. k = 0.02.
Test positions (cg-cand.csv): {'one candidate': 3, 'no teacher': 0, 'all alike': 86, 'kept': 910}.
Today's choice has the teacher's deep score in 34.2% of the positions; 8.0 candidates a position.

| Weights | Held-out pairs | Held-out top-1 | Test pairs | Test top-1 |
|---|---|---|---|---|
| The bot's | 60.3% | 34.1% | 61.5% | 32.2% |
| Fit, pull 0 | 61.9% | 34.3% | 64.2% | 35.9% |
| Fit, pull 0.0001 | 61.9% | 34.5% | 64.2% | 36.2% |
| Fit, pull 0.001 | 61.9% | 34.2% | 63.7% | 34.8% |
| Fit, pull 0.003 | 61.7% | 34.0% | 63.3% | 34.5% |
| Fit, pull 0.01 | 61.2% | 34.2% | 62.9% | 33.2% |
| Fit, pull 0.03 | 60.6% | 34.0% | 62.6% | 32.9% |
| Fit, pull 0.1 | 60.2% | 33.7% | 62.2% | 33.0% |

Chosen pull: 0.0001 (held-out top-1 34.5%), fitted again on every position.
On the test positions: pairs 63.9% (bot's 61.5%), top-1 35.3% (bot's 32.2%).

| Term | Bot | w | 25% | 50% | 100% |
|---|---|---|---|---|---|
| gold | 82 | 2.24 | 107 | 133 | 183 |
| income | 110 | 1.30 | 118 | 127 | 143 |
| cells | 124 | 1.98 | 154 | 185 | 245 |
| units | 86 | 1.51 | 97 | 108 | 130 |
| towers | 81 | 0.26 | 66 | 51 | 21 |
| pressure | 97 | 1.57 | 111 | 125 | 152 |
| standing | 123 | 2.25 | 161 | 200 | 276 |
| debt | 92 | 1.51 | 104 | 115 | 138 |
| shape | 96 | 1.62 | 111 | 126 | 156 |
| strong | 107 | 1.61 | 123 | 139 | 172 |
| idle | 126 | 2.65 | 178 | 230 | 334 |
| threatened | 121 | 2.24 | 159 | 196 | 272 |
| mines | 109 | 1.93 | 134 | 160 | 210 |
| wall | 88 | 1.88 | 107 | 127 | 165 |
| goal | 100 | 1.76 | 119 | 138 | 176 |
| voronoi | 100 | 1.00 | 100 | 100 | 100 |
| flank | 100 | 1.00 | 100 | 100 | 100 |

- 25%: `[107, 118, 154, 97, 66, 111, 161, 104, 111, 123, 178, 159, 134, 107, 119, 100, 100]`
- 50%: `[133, 127, 185, 108, 51, 125, 200, 115, 126, 139, 230, 196, 160, 127, 138, 100, 100]`
- 100%: `[183, 143, 245, 130, 21, 152, 276, 138, 156, 172, 334, 272, 210, 165, 176, 100, 100]`
