52667914 positions read in 9 s
50572655 positions to train on, 0 searches' leaves, 60000 kept aside, 256 units, 63306 weights
step 8000 after 547 s: loss 1.2842, aside score 0.7113 result 0.4658 from the teachers 11.73 points, gradient 37% noise, half at 2412 positions a step
step 16000 after 1098 s: loss 1.2781, aside score 0.7067 result 0.4645 from the teachers 10.86 points, gradient 43% noise, half at 3052 positions a step
step 24000 after 1638 s: loss 1.2768, aside score 0.7074 result 0.4647 from the teachers 10.18 points, gradient 51% noise, half at 4281 positions a step
step 32000 after 2183 s: loss 1.2724, aside score 0.7137 result 0.4617 from the teachers 9.71 points, gradient 71% noise, half at 9896 positions a step
step 40000 after 2722 s: loss 1.2726, aside score 0.7091 result 0.4620 from the teachers 9.30 points, gradient 93% noise, half at 52270 positions a step

| Turns | Network | Positions | Loss | Own entropy | Doubt lifted | Loss if rescaled | Slope | Calibration error | Brier | Winner right | Ranking | With the search |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all | this one | 332536 | 0.4427 | 0.4425 | 36.1% | 0.4426 | 1.00 | 0.53% | 0.1461 | 77.9% | 0.8715 | 0.881 |
| from 1 | this one | 61479 | 0.4604 | 0.4695 | 33.6% | 0.4601 | 1.06 | 0.91% | 0.1561 | 74.3% | 0.8489 | 0.972 |
| from 7 | this one | 179009 | 0.4454 | 0.4411 | 35.7% | 0.4453 | 0.98 | 0.59% | 0.1464 | 78.2% | 0.8711 | 0.884 |
| from 13 | this one | 87306 | 0.4217 | 0.4232 | 39.2% | 0.4213 | 1.01 | 1.05% | 0.1375 | 80.0% | 0.8854 | 0.835 |
| from 21 | this one | 4742 | 0.4994 | 0.4997 | 28.0% | 0.4992 | 1.00 | 2.52% | 0.1649 | 75.4% | 0.8364 | 0.771 |

| Network | Close positions in the right order | Units that vary | On or off | Never on | Between 0 and 1 at a time |
|---|---|---|---|---|---|
| this one | 86.87% | 71% | 6% | 23% | 16.2% |

score 0.7092 result 0.4620 from the teachers 9.29 points, in 3072 s
