54512015 positions read in 17 s
52343643 positions to train on, 0 searches' leaves, 60000 kept aside, 256 units, 63306 weights
step 8000 after 720 s: loss 1.2921, aside score 0.7298 result 0.4575 from the teachers 13.21 points, gradient 32% noise, half at 1920 positions a step
step 16000 after 1441 s: loss 1.2838, aside score 0.7344 result 0.4580 from the teachers 13.38 points, gradient 36% noise, half at 2333 positions a step
step 24000 after 2161 s: loss 1.2808, aside score 0.7203 result 0.4570 from the teachers 10.84 points, gradient 46% noise, half at 3470 positions a step
step 32000 after 2882 s: loss 1.2771, aside score 0.7114 result 0.4564 from the teachers 9.66 points, gradient 64% noise, half at 7379 positions a step
step 40000 after 3603 s: loss 1.2751, aside score 0.7115 result 0.4561 from the teachers 9.27 points, gradient 90% noise, half at 36773 positions a step

| Turns | Network | Positions | Loss | Own entropy | Doubt lifted | Loss if rescaled | Slope | Calibration error | Brier | Winner right | Ranking | With the search |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all | this one | 344788 | 0.4440 | 0.4431 | 35.9% | 0.4439 | 1.00 | 0.55% | 0.1467 | 77.8% | 0.8706 | 0.880 |
| from 1 | this one | 64032 | 0.4617 | 0.4701 | 33.4% | 0.4615 | 1.05 | 0.72% | 0.1567 | 74.2% | 0.8475 | 0.972 |
| from 7 | this one | 185602 | 0.4466 | 0.4417 | 35.6% | 0.4465 | 0.98 | 0.57% | 0.1469 | 78.1% | 0.8703 | 0.883 |
| from 13 | this one | 90242 | 0.4233 | 0.4237 | 38.9% | 0.4228 | 1.00 | 1.09% | 0.1381 | 79.9% | 0.8845 | 0.834 |
| from 21 | this one | 4912 | 0.4964 | 0.4994 | 28.4% | 0.4963 | 1.01 | 2.29% | 0.1637 | 75.9% | 0.8386 | 0.772 |

| Network | Close positions in the right order | Units that vary | On or off | Never on | Between 0 and 1 at a time |
|---|---|---|---|---|---|
| this one | 86.79% | 70% | 6% | 23% | 15.9% |

score 0.7114 result 0.4562 from the teachers 9.25 points, in 4131 s
