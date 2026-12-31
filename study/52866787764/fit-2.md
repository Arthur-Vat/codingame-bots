47779118 positions read in 8 s
45880304 positions to train on, 0 searches' leaves, 60000 kept aside, 128 units, 30282 weights
step 8000 after 139 s: loss 1.3291, aside score 0.7099 result 0.4682 from the teachers 20.73 points, gradient 9% noise, half at 411 positions a step
step 16000 after 276 s: loss 1.3221, aside score 0.7326 result 0.4638 from the teachers 20.56 points, gradient 12% noise, half at 560 positions a step
step 24000 after 412 s: loss 1.3178, aside score 0.7449 result 0.4650 from the teachers 20.45 points, gradient 17% noise, half at 862 positions a step
step 32000 after 548 s: loss 1.3118, aside score 0.7233 result 0.4650 from the teachers 19.16 points, gradient 30% noise, half at 1737 positions a step
step 40000 after 684 s: loss 1.3122, aside score 0.7208 result 0.4644 from the teachers 18.95 points, gradient 68% noise, half at 8624 positions a step

| Turns | Network | Positions | Loss | Own entropy | Doubt lifted | Loss if rescaled | Slope | Calibration error | Brier | Winner right | Ranking | With the search |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all | this one | 361834 | 0.4498 | 0.4442 | 35.1% | 0.4496 | 0.98 | 0.59% | 0.1486 | 77.5% | 0.8672 | 0.875 |
| from 1 | this one | 67319 | 0.4653 | 0.4713 | 32.9% | 0.4652 | 1.04 | 0.67% | 0.1577 | 74.2% | 0.8459 | 0.971 |
| from 7 | this one | 192862 | 0.4532 | 0.4420 | 34.6% | 0.4529 | 0.95 | 0.87% | 0.1493 | 77.7% | 0.8661 | 0.878 |
| from 13 | this one | 96043 | 0.4297 | 0.4273 | 38.0% | 0.4293 | 0.99 | 1.03% | 0.1402 | 79.6% | 0.8808 | 0.827 |
| from 21 | this one | 5610 | 0.4879 | 0.4830 | 29.6% | 0.4875 | 0.98 | 2.17% | 0.1591 | 77.0% | 0.8467 | 0.809 |

| Network | Close positions in the right order | Units that vary | On or off | Never on | Between 0 and 1 at a time |
|---|---|---|---|---|---|
| this one | 86.31% | 89% | 2% | 9% | 31.3% |

score 0.7208 result 0.4644 from the teachers 18.95 points, in 1158 s
