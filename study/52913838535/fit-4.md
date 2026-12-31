54470970 positions read in 22 s
52291614 positions to train on, 0 searches' leaves, 60000 kept aside, 256 units, 63306 weights
step 8000 after 770 s: loss 1.4133, aside score 0.6789 result 0.4616, gradient 41% noise, half at 2867 positions a step
step 16000 after 1540 s: loss 1.4043, aside score 0.6870 result 0.4601, gradient 47% noise, half at 3579 positions a step
step 24000 after 2312 s: loss 1.3981, aside score 0.6712 result 0.4587, gradient 56% noise, half at 5294 positions a step
step 32000 after 3083 s: loss 1.3922, aside score 0.6651 result 0.4563, gradient 71% noise, half at 10116 positions a step
step 40000 after 3857 s: loss 1.3900, aside score 0.6625 result 0.4559, gradient 94% noise, half at 60102 positions a step

| Turns | Network | Positions | Loss | Own entropy | Doubt lifted | Loss if rescaled | Slope | Calibration error | Brier | Winner right | Ranking | With the search |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all | this one | 343896 | 0.4412 | 0.4330 | 36.3% | 0.4406 | 0.97 | 1.20% | 0.1454 | 78.1% | 0.8731 | 0.889 |
| from 1 | this one | 62316 | 0.4539 | 0.4577 | 34.5% | 0.4539 | 1.02 | 0.67% | 0.1535 | 75.1% | 0.8552 | 0.973 |
| from 7 | this one | 185821 | 0.4425 | 0.4298 | 36.2% | 0.4419 | 0.95 | 1.12% | 0.1450 | 78.5% | 0.8737 | 0.891 |
| from 13 | this one | 90671 | 0.4256 | 0.4199 | 38.6% | 0.4237 | 0.98 | 2.26% | 0.1391 | 79.6% | 0.8838 | 0.846 |
| from 21 | this one | 5088 | 0.5174 | 0.4797 | 25.4% | 0.5135 | 0.87 | 3.57% | 0.1721 | 74.6% | 0.8243 | 0.790 |

| Network | Close positions in the right order | Units that vary | On or off | Never on | Between 0 and 1 at a time |
|---|---|---|---|---|---|
| this one | 87.06% | 72% | 5% | 23% | 16.1% |

score 0.6629 result 0.4559, in 3882 s
