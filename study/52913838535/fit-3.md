55544637 positions read in 22 s
53324279 positions to train on, 0 searches' leaves, 60000 kept aside, 256 units, 63306 weights
step 8000 after 723 s: loss 1.2994, aside score 0.7317 result 0.4619 from the teachers 14.99 points, gradient 20% noise, half at 1046 positions a step
step 16000 after 1446 s: loss 1.2925, aside score 0.7063 result 0.4633 from the teachers 13.42 points, gradient 25% noise, half at 1357 positions a step
step 24000 after 2169 s: loss 1.2857, aside score 0.7262 result 0.4606 from the teachers 12.82 points, gradient 35% noise, half at 2228 positions a step
step 32000 after 2892 s: loss 1.2727, aside score 0.7227 result 0.4578 from the teachers 11.12 points, gradient 52% noise, half at 4359 positions a step
step 40000 after 3615 s: loss 1.2728, aside score 0.7050 result 0.4570 from the teachers 9.30 points, gradient 85% noise, half at 23358 positions a step

| Turns | Network | Positions | Loss | Own entropy | Doubt lifted | Loss if rescaled | Slope | Calibration error | Brier | Winner right | Ranking | With the search |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all | this one | 354882 | 0.4458 | 0.4399 | 35.7% | 0.4456 | 0.97 | 0.63% | 0.1470 | 77.8% | 0.8700 | 0.881 |
| from 1 | this one | 66397 | 0.4623 | 0.4622 | 33.3% | 0.4623 | 1.00 | 0.87% | 0.1564 | 74.7% | 0.8501 | 0.973 |
| from 7 | this one | 191060 | 0.4459 | 0.4380 | 35.7% | 0.4458 | 0.97 | 0.59% | 0.1464 | 78.2% | 0.8711 | 0.884 |
| from 13 | this one | 92174 | 0.4310 | 0.4250 | 37.8% | 0.4306 | 0.97 | 1.02% | 0.1409 | 79.4% | 0.8799 | 0.830 |
| from 21 | this one | 5251 | 0.4896 | 0.4895 | 29.4% | 0.4892 | 1.00 | 2.16% | 0.1615 | 76.0% | 0.8431 | 0.793 |

| Network | Close positions in the right order | Units that vary | On or off | Never on | Between 0 and 1 at a time |
|---|---|---|---|---|---|
| this one | 86.73% | 70% | 6% | 23% | 15.9% |

score 0.7050 result 0.4570 from the teachers 9.30 points, in 4162 s
