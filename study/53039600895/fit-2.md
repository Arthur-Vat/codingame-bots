65001061 positions read in 26 s
62412121 positions to train on, 0 searches' leaves, 60000 kept aside, 128 units, 30282 weights
step 8000 after 138 s: loss 1.3833, aside score 0.7034 result 0.4693 threatened 0.3463 from the teachers 20.88 points, gradient 9% noise, half at 387 positions a step
step 16000 after 277 s: loss 1.3801, aside score 0.6947 result 0.4720 threatened 0.3461 from the teachers 21.41 points, gradient 11% noise, half at 524 positions a step
step 24000 after 415 s: loss 1.3731, aside score 0.7165 result 0.4697 threatened 0.3450 from the teachers 20.39 points, gradient 16% noise, half at 789 positions a step
step 32000 after 554 s: loss 1.3691, aside score 0.6999 result 0.4683 threatened 0.3485 from the teachers 19.55 points, gradient 28% noise, half at 1611 positions a step
step 40000 after 692 s: loss 1.3640, aside score 0.6986 result 0.4676 threatened 0.3469 from the teachers 19.35 points, gradient 70% noise, half at 9350 positions a step

| Turns | Network | Positions | Loss | Own entropy | Doubt lifted | Loss if rescaled | Slope | Calibration error | Brier | Winner right | Ranking | With the search |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all | this one | 367862 | 0.4439 | 0.4453 | 36.0% | 0.4439 | 1.01 | 0.37% | 0.1465 | 77.9% | 0.8709 | 0.877 |
| from 1 | this one | 70345 | 0.4667 | 0.4683 | 32.7% | 0.4666 | 1.01 | 0.53% | 0.1583 | 74.0% | 0.8443 | 0.971 |
| from 7 | this one | 196423 | 0.4451 | 0.4444 | 35.8% | 0.4451 | 1.00 | 0.45% | 0.1461 | 78.3% | 0.8716 | 0.879 |
| from 13 | this one | 95837 | 0.4229 | 0.4279 | 39.0% | 0.4228 | 1.02 | 0.69% | 0.1380 | 80.1% | 0.8846 | 0.830 |
| from 21 | this one | 5257 | 0.4804 | 0.4896 | 30.7% | 0.4801 | 1.04 | 2.50% | 0.1581 | 76.9% | 0.8497 | 0.773 |

| Network | Close positions in the right order | Units that vary | On or off | Never on | Between 0 and 1 at a time |
|---|---|---|---|---|---|
| this one | 86.86% | 91% | 0% | 9% | 31.5% |

score 0.6987 result 0.4676 threatened 0.3469 from the teachers 19.34 points, in 996 s
