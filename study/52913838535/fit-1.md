54470970 positions read in 25 s
52291614 positions to train on, 0 searches' leaves, 60000 kept aside, 256 units, 63306 weights
step 8000 after 721 s: loss 1.2848, aside score 0.7267 result 0.4586 from the teachers 12.52 points, gradient 32% noise, half at 1914 positions a step
step 16000 after 1444 s: loss 1.2822, aside score 0.7032 result 0.4579 from the teachers 10.88 points, gradient 35% noise, half at 2253 positions a step
step 24000 after 2166 s: loss 1.2763, aside score 0.7184 result 0.4571 from the teachers 10.59 points, gradient 45% noise, half at 3398 positions a step
step 32000 after 2889 s: loss 1.2709, aside score 0.7111 result 0.4554 from the teachers 9.69 points, gradient 64% noise, half at 7143 positions a step
step 40000 after 3611 s: loss 1.2699, aside score 0.7115 result 0.4554 from the teachers 9.00 points, gradient 92% noise, half at 45741 positions a step

| Turns | Network | Positions | Loss | Own entropy | Doubt lifted | Loss if rescaled | Slope | Calibration error | Brier | Winner right | Ranking | With the search |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all | this one | 343896 | 0.4400 | 0.4394 | 36.5% | 0.4400 | 1.00 | 0.49% | 0.1449 | 78.2% | 0.8737 | 0.882 |
| from 1 | this one | 62316 | 0.4544 | 0.4639 | 34.4% | 0.4542 | 1.06 | 0.97% | 0.1536 | 74.9% | 0.8548 | 0.972 |
| from 7 | this one | 185821 | 0.4414 | 0.4378 | 36.3% | 0.4413 | 0.99 | 0.48% | 0.1446 | 78.6% | 0.8741 | 0.884 |
| from 13 | this one | 90671 | 0.4231 | 0.4232 | 39.0% | 0.4227 | 1.00 | 1.00% | 0.1380 | 79.9% | 0.8846 | 0.837 |
| from 21 | this one | 5088 | 0.5173 | 0.4844 | 25.4% | 0.5148 | 0.88 | 2.82% | 0.1718 | 74.5% | 0.8239 | 0.778 |

| Network | Close positions in the right order | Units that vary | On or off | Never on | Between 0 and 1 at a time |
|---|---|---|---|---|---|
| this one | 87.07% | 70% | 7% | 23% | 16.0% |

score 0.7116 result 0.4555 from the teachers 9.00 points, in 4148 s
