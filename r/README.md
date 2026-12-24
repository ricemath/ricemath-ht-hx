# ricemathhthx for R

This package calculates heat moved between two flowing streams in R.
It finds heat moved, device size and outlet temperatures.

## Quick start

```r
# plain call
counterflow_effectiveness(2.0, 0.5)
```

## Calls with uncertain numbers

A number of S3 class `uncertain` can go in the same place, under the same function name.
The package does not import an uncertainty package. It uses the accessors `nominal()` and `std_dev()` of the class.

| Plain call | Uncertain call |
|---|---|
| `counterflow_effectiveness(2.0, 0.5)` returns a number. | `counterflow_effectiveness(ntu_u, 0.5)` returns the same value as an `uncertain` object with its standard deviation. |

Plain calls do not change.
A result near a corner or input limit carries a `near_limit` warning.
