55544637 positions read in 23 s
53324279 positions to train on, 0 searches' leaves, 60000 kept aside, 256 units, 63306 weights
step 8000 after 706 s: loss 1.2862, aside score 0.7239 result 0.4595 from the teachers 12.44 points, gradient 32% noise, half at 1945 positions a step
step 16000 after 1411 s: loss 1.2838, aside score 0.7110 result 0.4584 from the teachers 11.91 points, gradient 36% noise, half at 2305 positions a step
step 24000 after 2116 s: loss 1.2782, aside score 0.7094 result 0.4578 from the teachers 10.62 points, gradient 45% noise, half at 3373 positions a step
step 32000 after 2822 s: loss 1.2719, aside score 0.7060 result 0.4579 from the teachers 9.65 points, gradient 63% noise, half at 6908 positions a step
step 40000 after 3528 s: loss 1.2714, aside score 0.7044 result 0.4570 from the teachers 9.10 points, gradient 91% noise, half at 41435 positions a step

| Turns | Network | Positions | Loss | Own entropy | Doubt lifted | Loss if rescaled | Slope | Calibration error | Brier | Winner right | Ranking | With the search |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all | this one | 354882 | 0.4455 | 0.4398 | 35.7% | 0.4453 | 0.98 | 0.65% | 0.1469 | 77.9% | 0.8702 | 0.881 |
| from 1 | this one | 66397 | 0.4623 | 0.4622 | 33.3% | 0.4623 | 1.00 | 0.82% | 0.1564 | 74.7% | 0.8501 | 0.973 |
| from 7 | this one | 191060 | 0.4457 | 0.4379 | 35.7% | 0.4455 | 0.97 | 0.65% | 0.1463 | 78.2% | 0.8713 | 0.884 |
| from 13 | this one | 92174 | 0.4304 | 0.4249 | 37.9% | 0.4300 | 0.98 | 1.05% | 0.1407 | 79.5% | 0.8803 | 0.831 |
| from 21 | this one | 5251 | 0.4880 | 0.4895 | 29.6% | 0.4877 | 1.01 | 2.26% | 0.1610 | 76.1% | 0.8440 | 0.795 |

| Network | Close positions in the right order | Units that vary | On or off | Never on | Between 0 and 1 at a time |
|---|---|---|---|---|---|
| this one | 86.74% | 71% | 7% | 23% | 16.0% |

score 0.7045 result 0.4570 from the teachers 9.09 points, in 4221 s
