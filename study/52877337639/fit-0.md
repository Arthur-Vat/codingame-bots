52944158 positions read in 10 s
50826264 positions to train on, 0 searches' leaves, 60000 kept aside, 256 units, 63306 weights
step 8000 after 513 s: loss 1.2802, aside score 0.7101 result 0.4590 from the teachers 12.38 points, gradient 38% noise, half at 2558 positions a step
step 16000 after 1034 s: loss 1.2783, aside score 0.7042 result 0.4582 from the teachers 11.37 points, gradient 42% noise, half at 3003 positions a step
step 24000 after 1576 s: loss 1.2730, aside score 0.7056 result 0.4583 from the teachers 11.14 points, gradient 52% noise, half at 4466 positions a step
step 32000 after 2126 s: loss 1.2711, aside score 0.6887 result 0.4564 from the teachers 9.49 points, gradient 70% noise, half at 9379 positions a step
step 40000 after 2643 s: loss 1.2685, aside score 0.6926 result 0.4565 from the teachers 9.13 points, gradient 92% noise, half at 49811 positions a step

| Turns | Network | Positions | Loss | Own entropy | Doubt lifted | Loss if rescaled | Slope | Calibration error | Brier | Winner right | Ranking | With the search |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all | this one | 333951 | 0.4399 | 0.4389 | 36.5% | 0.4398 | 1.00 | 0.51% | 0.1449 | 78.2% | 0.8737 | 0.882 |
| from 1 | this one | 60392 | 0.4548 | 0.4634 | 34.4% | 0.4546 | 1.05 | 0.87% | 0.1537 | 75.0% | 0.8547 | 0.972 |
| from 7 | this one | 180220 | 0.4413 | 0.4374 | 36.3% | 0.4412 | 0.98 | 0.55% | 0.1446 | 78.6% | 0.8741 | 0.885 |
| from 13 | this one | 88357 | 0.4225 | 0.4227 | 39.0% | 0.4222 | 1.00 | 0.95% | 0.1378 | 79.9% | 0.8850 | 0.837 |
| from 21 | this one | 4982 | 0.5173 | 0.4837 | 25.4% | 0.5147 | 0.87 | 2.76% | 0.1718 | 74.4% | 0.8239 | 0.777 |

| Network | Close positions in the right order | Units that vary | On or off | Never on | Between 0 and 1 at a time |
|---|---|---|---|---|---|
| this one | 87.08% | 71% | 7% | 23% | 16.2% |

score 0.6924 result 0.4565 from the teachers 9.12 points, in 3177 s
