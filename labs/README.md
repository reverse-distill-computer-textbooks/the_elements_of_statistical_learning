# Ridge shrinkage with one feature

Fit a through-origin slope with squared loss plus λ times the squared slope. This matches the slope of a ridge fit with an unpenalized intercept only after both variables are centered. The demo is centered; the exhaustive test includes other samples and explicitly fits through the origin. Nonnegative λ is assumed and the denominator must be positive. At λ=0 the slope is least squares, provided the feature has nonzero energy.

From the repository root:

```sh
python3 labs/ridge.py
python3 labs/ridge.py --test
rustc --edition=2021 -D warnings labs/ridge.rs -o /tmp/esl-ridge
/tmp/esl-ridge
/tmp/esl-ridge --test
```

The example slope is 3, 1.5, then 0.75. The test compares the normal-equation result against bounded ternary search of the original objective on 46,875 cases. Each fixture has a strictly convex objective and its optimum is inside the search interval: the absolute cross-product is at most 12 and the denominator at least 1. This numerical oracle is for small tests, not a production solver.

Rescale the feature by ten and rerun. Why does the same λ no longer imply the same fitted predictions? Penalty strength depends on feature scale.
