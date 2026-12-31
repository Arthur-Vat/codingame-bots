48267287 positions read in 14 s
46336558 positions to train on, 0 searches' leaves, 60000 kept aside, 256 units, 63306 weights
step 8000 after 708 s: loss 1.2801, aside score 0.6958 result 0.4616 from the teachers 12.29 points, gradient 32% noise, half at 1943 positions a step
step 16000 after 1416 s: loss 1.2754, aside score 0.6924 result 0.4607 from the teachers 11.47 points, gradient 37% noise, half at 2402 positions a step
step 24000 after 2124 s: loss 1.2701, aside score 0.6647 result 0.4597 from the teachers 10.59 points, gradient 46% noise, half at 3501 positions a step
step 32000 after 2833 s: loss 1.2671, aside score 0.6795 result 0.4584 from the teachers 9.40 points, gradient 65% noise, half at 7445 positions a step
step 40000 after 3542 s: loss 1.2650, aside score 0.6806 result 0.4584 from the teachers 9.05 points, gradient 92% noise, half at 48590 positions a step

| Turns | Network | Positions | Loss | Own entropy | Doubt lifted | Loss if rescaled | Slope | Calibration error | Brier | Winner right | Ranking | With the search |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all | this one | 370042 | 0.4366 | 0.4389 | 37.0% | 0.4365 | 1.01 | 0.51% | 0.1438 | 78.4% | 0.8756 | 0.883 |
| from 1 | this one | 67404 | 0.4528 | 0.4617 | 34.7% | 0.4526 | 1.05 | 0.59% | 0.1529 | 75.4% | 0.8564 | 0.972 |
| from 7 | this one | 199492 | 0.4374 | 0.4373 | 36.9% | 0.4373 | 1.00 | 0.45% | 0.1435 | 78.6% | 0.8760 | 0.886 |
| from 13 | this one | 97856 | 0.4206 | 0.4240 | 39.3% | 0.4202 | 1.01 | 0.99% | 0.1370 | 80.1% | 0.8862 | 0.836 |
| from 21 | this one | 5290 | 0.4961 | 0.4803 | 28.4% | 0.4952 | 0.94 | 1.87% | 0.1632 | 76.3% | 0.8397 | 0.773 |

| Network | Close positions in the right order | Units that vary | On or off | Never on | Between 0 and 1 at a time |
|---|---|---|---|---|---|
| this one | 87.26% | 70% | 6% | 23% | 16.0% |

score 0.6810 result 0.4584 from the teachers 9.06 points, in 4145 s
