53776094 positions read in 15 s
51628280 positions to train on, 0 searches' leaves, 60000 kept aside, 256 units, 63306 weights
step 8000 after 706 s: loss 1.2812, aside score 0.7111 result 0.4580 from the teachers 11.95 points, gradient 37% noise, half at 2435 positions a step
step 16000 after 1414 s: loss 1.2780, aside score 0.6977 result 0.4581 from the teachers 11.06 points, gradient 42% noise, half at 2973 positions a step
step 24000 after 2121 s: loss 1.2785, aside score 0.7111 result 0.4564 from the teachers 11.04 points, gradient 53% noise, half at 4602 positions a step
step 32000 after 2828 s: loss 1.2729, aside score 0.6980 result 0.4557 from the teachers 9.46 points, gradient 68% noise, half at 8750 positions a step
step 40000 after 3536 s: loss 1.2705, aside score 0.6971 result 0.4555 from the teachers 9.16 points, gradient 93% noise, half at 53143 positions a step

| Turns | Network | Positions | Loss | Own entropy | Doubt lifted | Loss if rescaled | Slope | Calibration error | Brier | Winner right | Ranking | With the search |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all | this one | 343363 | 0.4450 | 0.4393 | 35.8% | 0.4449 | 0.97 | 0.62% | 0.1468 | 77.9% | 0.8705 | 0.882 |
| from 1 | this one | 64089 | 0.4624 | 0.4617 | 33.3% | 0.4624 | 1.00 | 0.81% | 0.1565 | 74.7% | 0.8498 | 0.973 |
| from 7 | this one | 184798 | 0.4453 | 0.4372 | 35.8% | 0.4451 | 0.97 | 0.60% | 0.1462 | 78.3% | 0.8715 | 0.885 |
| from 13 | this one | 89368 | 0.4296 | 0.4245 | 38.0% | 0.4292 | 0.98 | 0.97% | 0.1404 | 79.5% | 0.8808 | 0.831 |
| from 21 | this one | 5108 | 0.4875 | 0.4884 | 29.7% | 0.4873 | 1.00 | 1.77% | 0.1609 | 76.0% | 0.8443 | 0.795 |

| Network | Close positions in the right order | Units that vary | On or off | Never on | Between 0 and 1 at a time |
|---|---|---|---|---|---|
| this one | 86.73% | 71% | 5% | 23% | 16.3% |

score 0.6968 result 0.4555 from the teachers 9.14 points, in 4204 s
