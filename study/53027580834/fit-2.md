54512015 positions read in 15 s
52343643 positions to train on, 0 searches' leaves, 60000 kept aside, 128 units, 30282 weights
step 8000 after 147 s: loss 1.3816, aside score 0.7350 result 0.4666 threatened 0.3998 from the teachers 21.46 points, gradient 9% noise, half at 405 positions a step
step 16000 after 293 s: loss 1.3769, aside score 0.7467 result 0.4647 threatened 0.3988 from the teachers 21.13 points, gradient 12% noise, half at 532 positions a step
step 24000 after 439 s: loss 1.3674, aside score 0.7576 result 0.4628 threatened 0.3980 from the teachers 20.39 points, gradient 17% noise, half at 833 positions a step
step 32000 after 584 s: loss 1.3636, aside score 0.7475 result 0.4636 threatened 0.3981 from the teachers 19.61 points, gradient 30% noise, half at 1757 positions a step
step 40000 after 731 s: loss 1.3626, aside score 0.7491 result 0.4631 threatened 0.3985 from the teachers 19.45 points, gradient 70% noise, half at 9473 positions a step

| Turns | Network | Positions | Loss | Own entropy | Doubt lifted | Loss if rescaled | Slope | Calibration error | Brier | Winner right | Ranking | With the search |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all | this one | 359885 | 0.4474 | 0.4444 | 35.5% | 0.4474 | 0.99 | 0.42% | 0.1480 | 77.6% | 0.8684 | 0.860 |
| from 1 | this one | 64032 | 0.4655 | 0.4717 | 32.8% | 0.4654 | 1.04 | 0.62% | 0.1582 | 73.9% | 0.8437 | 0.970 |
| from 7 | this one | 188497 | 0.4518 | 0.4457 | 34.8% | 0.4517 | 0.97 | 0.56% | 0.1487 | 77.8% | 0.8670 | 0.871 |
| from 13 | this one | 101969 | 0.4244 | 0.4221 | 38.8% | 0.4242 | 0.99 | 0.68% | 0.1390 | 79.7% | 0.8836 | 0.802 |
| from 21 | this one | 5387 | 0.5172 | 0.4976 | 25.4% | 0.5163 | 0.92 | 2.52% | 0.1713 | 74.8% | 0.8240 | 0.729 |

| Network | Close positions in the right order | Units that vary | On or off | Never on | Between 0 and 1 at a time |
|---|---|---|---|---|---|
| this one | 86.55% | 89% | 2% | 9% | 31.1% |

score 0.7496 result 0.4631 threatened 0.3985 from the teachers 19.46 points, in 962 s
