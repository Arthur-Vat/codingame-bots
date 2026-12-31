35759491 positions read in 10 s
34334271 positions to train on, 0 searches' leaves, 60000 kept aside, 256 units, 63306 weights
step 8000 after 708 s: loss 1.2534, aside score 0.6644 result 0.4533 from the teachers 13.72 points, gradient 33% noise, half at 1977 positions a step
step 16000 after 1415 s: loss 1.2506, aside score 0.6353 result 0.4543 from the teachers 11.43 points, gradient 35% noise, half at 2223 positions a step
step 24000 after 2125 s: loss 1.2478, aside score 0.6284 result 0.4514 from the teachers 9.70 points, gradient 47% noise, half at 3573 positions a step
step 32000 after 2833 s: loss 1.2390, aside score 0.6352 result 0.4513 from the teachers 8.72 points, gradient 63% noise, half at 7003 positions a step
step 40000 after 3541 s: loss 1.2371, aside score 0.6332 result 0.4510 from the teachers 8.17 points, gradient 91% noise, half at 41129 positions a step

| Turns | Network | Positions | Loss | Own entropy | Doubt lifted | Loss if rescaled | Slope | Calibration error | Brier | Winner right | Ranking | With the search |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all | this one | 344260 | 0.4302 | 0.4311 | 37.9% | 0.4302 | 1.00 | 0.45% | 0.1411 | 79.1% | 0.8801 | 0.893 |
| from 1 | this one | 56376 | 0.4420 | 0.4511 | 36.2% | 0.4417 | 1.05 | 0.95% | 0.1482 | 76.8% | 0.8673 | 0.970 |
| from 7 | this one | 186494 | 0.4321 | 0.4288 | 37.7% | 0.4321 | 0.99 | 0.52% | 0.1413 | 79.2% | 0.8797 | 0.900 |
| from 13 | this one | 95809 | 0.4163 | 0.4209 | 39.9% | 0.4160 | 1.02 | 0.73% | 0.1354 | 80.3% | 0.8888 | 0.849 |
| from 21 | this one | 5581 | 0.4889 | 0.4834 | 29.5% | 0.4888 | 0.98 | 1.89% | 0.1617 | 76.0% | 0.8431 | 0.805 |

| Network | Close positions in the right order | Units that vary | On or off | Never on | Between 0 and 1 at a time |
|---|---|---|---|---|---|
| this one | 87.52% | 70% | 6% | 23% | 16.0% |

score 0.6334 result 0.4511 from the teachers 8.17 points, in 3986 s
