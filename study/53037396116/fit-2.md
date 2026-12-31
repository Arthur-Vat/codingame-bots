15378 pairs aside
weights 7780
/home/runner/work/codingame-bots/codingame-bots/target/study/src/games/ice-and-fire/trainer/conv/near.py:53: RuntimeWarning: overflow encountered in exp
  for _ in range(15): q=1/(1+np.exp(-X@c)); c-=np.linalg.solve(X.T@(X*(q*(1-q))[:,None])+.1*np.eye(2),X.T@(q-y)+.1*(c-[1,0]))
the networks alone (all, threatened, early, pairs): 0.4504 0.3754 0.4696 0.3685
8 min, 3897 steps, 8303/s, train 0.6557, aside 0.4452 0.3753 0.4663 0.3355
16 min, 7628 steps, 8130/s, train 0.6549, aside 0.4435 0.3728 0.4657 0.3347
24 min, 11379 steps, 8087/s, train 0.6528, aside 0.4423 0.3714 0.4651 0.3339
32 min, 14957 steps, 7974/s, train 0.6538, aside 0.442 0.3712 0.4651 0.334
40 min, 18435 steps, 7863/s, train 0.6504, aside 0.4416 0.371 0.4649 0.3338
48 min, 22037 steps, 7833/s, train 0.6531, aside 0.4413 0.3704 0.4648 0.3336
56 min, 25641 steps, 7812/s, train 0.6514, aside 0.4413 0.3707 0.4647 0.3337
end 27371 steps, aside 0.4413 0.3708 0.4647 0.3337
