49147803 positions read in 14 s
47184042 positions to train on, 0 searches' leaves, 60000 kept aside, 256 units, 63306 weights
step 8000 after 708 s: loss 1.2830, aside score 0.7118 result 0.4612 from the teachers 11.94 points, gradient 32% noise, half at 1889 positions a step
step 16000 after 1418 s: loss 1.2800, aside score 0.7418 result 0.4600 from the teachers 13.43 points, gradient 38% noise, half at 2458 positions a step
step 24000 after 2126 s: loss 1.2738, aside score 0.6980 result 0.4591 from the teachers 10.79 points, gradient 44% noise, half at 3275 positions a step
step 32000 after 2836 s: loss 1.2701, aside score 0.7060 result 0.4596 from the teachers 9.69 points, gradient 65% noise, half at 7502 positions a step
step 40000 after 3545 s: loss 1.2691, aside score 0.7030 result 0.4582 from the teachers 9.14 points, gradient 90% noise, half at 38868 positions a step

| Turns | Network | Positions | Loss | Own entropy | Doubt lifted | Loss if rescaled | Slope | Calibration error | Brier | Winner right | Ranking | With the search |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all | this one | 377821 | 0.4400 | 0.4391 | 36.5% | 0.4399 | 1.00 | 0.49% | 0.1448 | 78.2% | 0.8737 | 0.883 |
| from 1 | this one | 70033 | 0.4560 | 0.4610 | 34.2% | 0.4560 | 1.03 | 0.99% | 0.1542 | 74.8% | 0.8531 | 0.973 |
| from 7 | this one | 203568 | 0.4400 | 0.4365 | 36.5% | 0.4400 | 0.99 | 0.39% | 0.1442 | 78.7% | 0.8749 | 0.887 |
| from 13 | this one | 98411 | 0.4253 | 0.4262 | 38.6% | 0.4249 | 1.00 | 1.07% | 0.1385 | 79.9% | 0.8836 | 0.833 |
| from 21 | this one | 5809 | 0.4969 | 0.4833 | 28.3% | 0.4962 | 0.95 | 1.84% | 0.1634 | 76.4% | 0.8389 | 0.801 |

| Network | Close positions in the right order | Units that vary | On or off | Never on | Between 0 and 1 at a time |
|---|---|---|---|---|---|
| this one | 87.18% | 70% | 6% | 23% | 16.1% |

score 0.7028 result 0.4582 from the teachers 9.12 points, in 4159 s
