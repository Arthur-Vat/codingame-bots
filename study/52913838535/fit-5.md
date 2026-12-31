54512015 positions read in 18 s
52343643 positions to train on, 0 searches' leaves, 60000 kept aside, 256 units, 63306 weights
step 8000 after 721 s: loss 1.2809, aside score 0.7390 result 0.4579 from the teachers 12.58 points, gradient 45% noise, half at 3418 positions a step
step 16000 after 1444 s: loss 1.2799, aside score 0.7082 result 0.4570 from the teachers 10.18 points, gradient 50% noise, half at 4049 positions a step
step 24000 after 2166 s: loss 1.2789, aside score 0.6949 result 0.4567 from the teachers 9.37 points, gradient 59% noise, half at 5848 positions a step
step 32000 after 2890 s: loss 1.2719, aside score 0.7183 result 0.4555 from the teachers 9.88 points, gradient 75% noise, half at 12541 positions a step
step 40000 after 3612 s: loss 1.2741, aside score 0.7115 result 0.4559 from the teachers 9.06 points, gradient 95% noise, half at 81279 positions a step

| Turns | Network | Positions | Loss | Own entropy | Doubt lifted | Loss if rescaled | Slope | Calibration error | Brier | Winner right | Ranking | With the search |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all | this one | 344788 | 0.4440 | 0.4429 | 35.9% | 0.4439 | 1.00 | 0.54% | 0.1466 | 77.8% | 0.8707 | 0.880 |
| from 1 | this one | 64032 | 0.4616 | 0.4698 | 33.4% | 0.4614 | 1.05 | 0.56% | 0.1567 | 74.3% | 0.8476 | 0.972 |
| from 7 | this one | 185602 | 0.4467 | 0.4416 | 35.6% | 0.4466 | 0.98 | 0.59% | 0.1469 | 78.1% | 0.8703 | 0.883 |
| from 13 | this one | 90242 | 0.4232 | 0.4236 | 38.9% | 0.4228 | 1.00 | 1.11% | 0.1381 | 79.9% | 0.8846 | 0.834 |
| from 21 | this one | 4912 | 0.4963 | 0.4988 | 28.4% | 0.4961 | 1.01 | 2.97% | 0.1637 | 75.9% | 0.8387 | 0.773 |

| Network | Close positions in the right order | Units that vary | On or off | Never on | Between 0 and 1 at a time |
|---|---|---|---|---|---|
| this one | 86.78% | 70% | 6% | 23% | 16.1% |

score 0.7112 result 0.4559 from the teachers 9.04 points, in 4143 s
