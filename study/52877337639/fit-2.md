53776094 positions read in 16 s
51628280 positions to train on, 0 searches' leaves, 60000 kept aside, 128 units, 30282 weights
step 8000 after 202 s: loss 1.3240, aside score 0.7376 result 0.4658 from the teachers 20.38 points, gradient 12% noise, half at 570 positions a step
step 16000 after 405 s: loss 1.3221, aside score 0.7413 result 0.4645 from the teachers 20.58 points, gradient 15% noise, half at 736 positions a step
step 24000 after 608 s: loss 1.3163, aside score 0.7198 result 0.4649 from the teachers 19.12 points, gradient 20% noise, half at 1026 positions a step
step 32000 after 812 s: loss 1.3117, aside score 0.7123 result 0.4633 from the teachers 18.58 points, gradient 35% noise, half at 2223 positions a step
step 40000 after 1015 s: loss 1.3093, aside score 0.7198 result 0.4635 from the teachers 18.54 points, gradient 72% noise, half at 10539 positions a step

| Turns | Network | Positions | Loss | Own entropy | Doubt lifted | Loss if rescaled | Slope | Calibration error | Brier | Winner right | Ranking | With the search |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all | this one | 343363 | 0.4516 | 0.4427 | 34.8% | 0.4513 | 0.96 | 0.70% | 0.1492 | 77.5% | 0.8663 | 0.876 |
| from 1 | this one | 64089 | 0.4663 | 0.4648 | 32.7% | 0.4663 | 0.99 | 0.79% | 0.1579 | 74.5% | 0.8468 | 0.972 |
| from 7 | this one | 184798 | 0.4519 | 0.4398 | 34.8% | 0.4515 | 0.95 | 0.80% | 0.1485 | 77.9% | 0.8675 | 0.880 |
| from 13 | this one | 89368 | 0.4375 | 0.4304 | 36.9% | 0.4371 | 0.97 | 0.95% | 0.1433 | 79.1% | 0.8758 | 0.823 |
| from 21 | this one | 5108 | 0.5039 | 0.4859 | 27.3% | 0.5031 | 0.93 | 2.66% | 0.1678 | 74.7% | 0.8322 | 0.780 |

| Network | Close positions in the right order | Units that vary | On or off | Never on | Between 0 and 1 at a time |
|---|---|---|---|---|---|
| this one | 86.34% | 91% | 0% | 9% | 32.0% |

score 0.7198 result 0.4635 from the teachers 18.54 points, in 1720 s
