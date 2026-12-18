# Start here

An independent companion to *The Elements of Statistical Learning* by Trevor Hastie, Robert Tibshirani, and Jerome Friedman ([Springer, 2001 first edition](https://link.springer.com/book/10.1007/978-0-387-21606-5)). The order follows the publisher’s first-edition front matter, not the revised 2009 contents.

## Choosing how much to fit

Two models can give almost identical training predictions but assign very different weights to two closely related sensors. A penalty can shrink those weights, giving up some fit to make the model less sensitive to the observations. Whether this helps is a question for held-out data, not for the training loss.

![The slope shrinks toward zero as the ridge penalty grows](../assets/ridge-shrinkage.svg)

## Ridge lab

Fit a **one-feature ridge regression** through the origin, then check the slope against a separate numerical minimizer of the penalized objective. The demo is centered, so its slope is also the slope of a fit with an unpenalized intercept. The exhaustive tests use the through-origin model directly.

- [Python implementation](../labs/ridge.py)
- [Rust implementation](../labs/ridge.rs)
- [Lab instructions](../labs/README.md)
