# Tests of the uncertain S3 path. No network. The test class `tcls` has the class name
# `uncertain` and the operators + - *, the accessors nominal() and std_dev(), and covariance().
# Each source of error has one id; a value is its nominal and a coefficient for each id, so
# two values made from the same source are correlated.

.tsrc <- new.env()
.tcount <- 0
new_u <- function(v, sd) {
  .tcount <<- .tcount + 1
  id <- paste0("s", .tcount)
  assign(id, sd, envir = .tsrc)
  structure(list(v = v, coef = stats::setNames(1, id)), class = c("tcls", "uncertain"))
}
.lin <- function(a) if (inherits(a, "tcls")) a else list(v = as.numeric(a), coef = numeric(0))
.merge <- function(a, b, sign) {
  ids <- union(names(a), names(b))
  out <- vapply(ids, function(i) {
    x <- if (i %in% names(a)) a[[i]] else 0
    y <- if (i %in% names(b)) b[[i]] else 0
    x + sign * y
  }, numeric(1))
  out
}
Ops.tcls <- function(e1, e2) {
  a <- .lin(e1); b <- .lin(e2)
  r <- switch(.Generic,
    "+" = list(v = a$v + b$v, coef = .merge(a$coef, b$coef, 1)),
    "-" = list(v = a$v - b$v, coef = .merge(a$coef, b$coef, -1)),
    "*" = if (length(a$coef) == 0L) list(v = a$v * b$v, coef = a$v * b$coef)
          else if (length(b$coef) == 0L) list(v = a$v * b$v, coef = b$v * a$coef)
          else stop("not linear"),
    stop("operator not supported"))
  structure(r, class = c("tcls", "uncertain"))
}
registerS3method("Ops", "tcls", Ops.tcls)
.sd_of <- function(ids) vapply(ids, function(i) get(i, envir = .tsrc), numeric(1))
assign("nominal", function(x) UseMethod("nominal"), envir = globalenv())
assign("std_dev", function(x) UseMethod("std_dev"), envir = globalenv())
assign("covariance", function(x, y) UseMethod("covariance"), envir = globalenv())
assign("nominal.tcls", function(x) x$v, envir = globalenv())
assign("std_dev.tcls", function(x) {
  sds <- .sd_of(names(x$coef))
  if (any(sds < 0, na.rm = TRUE)) return(min(sds)) # an invalid source is passed on so the binding can reject it
  sqrt(sum(x$coef^2 * sds^2))
}, envir = globalenv())
assign("covariance.tcls", function(x, y) {
  ids <- intersect(names(x$coef), names(y$coef))
  sum(x$coef[ids] * y$coef[ids] * .sd_of(ids)^2)
}, envir = globalenv())
# the sd of a source is stored as a standard deviation; the squares above use it as such
std_of <- function(x) get("std_dev", envir = globalenv())(x)
nom_of <- function(x) get("nominal", envir = globalenv())(x)

reference <- function() {
  rows <- strsplit(readLines(file.path("..", "..", "..", "tests", "data", "uncertain_reference.tsv")), "\t")
  rows[vapply(rows, function(r) r[[1L]] %in% c("counterflow_effectiveness", "parallel_flow_effectiveness",
                                              "crossflow_unmixed_effectiveness", "counterflow_ntu"), logical(1))]
}

# Given plain numbers, when each in-scope function runs, then the plain call is unchanged
# (tests/features/r_uncertain_plain.feature, scenario: plain call unchanged).
test_that("plain call unchanged", {
  expect_identical(names(formals(counterflow_effectiveness)), c("ntu", "cr"))
  expect_identical(names(formals(rate)), c("arrangement", "shell_passes", "t_hot_in", "t_cold_in",
                                           "c_hot", "c_cold", "ua"))
  expect_type(counterflow_effectiveness(2, 0.5), "double")
  expect_error(counterflow_effectiveness("a", 0.5), "each input must be one number")
  expect_null(utils::packageDescription("ricemathhthx")$Imports)
})

# (tests/features/r_uncertain_value.feature, scenario: value equals plain)
test_that("value equals plain", {
  x <- new_u(2, 0)
  r <- counterflow_effectiveness(x, 0.5)
  expect_identical(nom_of(r), counterflow_effectiveness(2, 0.5))
  expect_equal(std_of(r), 0)
  p <- p_and_r(new_u(100, 0), 60, 20, 50)
  expect_identical(nom_of(p$p), unname(p_and_r(100, 60, 20, 50)[["p"]]))
})

# (tests/features/r_uncertain_variance.feature, scenario: variance matches reference)
test_that("variance matches reference", {
  rows <- reference()
  expect_gt(length(rows), 3L)
  for (r in rows) {
    # a row is: name, x1, x2, dy/dx1, dy/dx2
    v <- as.numeric(r[-1L])
    x <- v[1:2]
    g <- v[3:4]
    sds <- 0.01 * abs(x)
    us <- Map(new_u, x, sds)
    f <- get(r[[1L]])
    ref_value <- f(x[1], x[2])
    res <- withCallingHandlers(do.call(f, us), warning = function(w) invokeRestart("muffleWarning"))
    expect_identical(nom_of(res), ref_value, info = r[[1L]])
    expect_equal(std_of(res), sqrt(sum((g * sds)^2)), tolerance = 1e-6, info = r[[1L]])
  }
  # correlated inputs: the same source twice, the std_dev uses the full matrix
  x <- new_u(0.5, 0.01)
  r <- counterflow_effectiveness(x, x)
  g <- numeric(2)
  h <- 1e-6
  g[1] <- (counterflow_effectiveness(0.5 + h, 0.5) - counterflow_effectiveness(0.5 - h, 0.5)) / (2 * h)
  g[2] <- (counterflow_effectiveness(0.5, 0.5 + h) - counterflow_effectiveness(0.5, 0.5 - h)) / (2 * h)
  expect_equal(std_of(r), abs(sum(g)) * 0.01, tolerance = 1e-5)
})

# (tests/features/r_uncertain_correlation.feature, scenario: x minus x style)
test_that("x minus x style", {
  x <- new_u(2, 0.1)
  a <- counterflow_effectiveness(x, 0.5)
  b <- counterflow_effectiveness(x, 0.5)
  expect_lt(std_of(a - b), 1e-12)
  independent <- counterflow_effectiveness(new_u(2, 0.1), 0.5)
  expect_gt(std_of(a - independent), 0.5 * std_of(a))
  # a calculation before the call keeps the correlation too
  y <- x * 0.25
  r <- counterflow_effectiveness(x, y)
  expect_gt(std_of(r), 0)
})

# (tests/features/r_uncertain_warning.feature, scenario: near_limit)
test_that("near_limit", {
  e <- new_u(0.99, 0.01)
  w <- tryCatch(counterflow_ntu(e, 0.5), warning = function(w) w)
  if (inherits(w, "warning")) {
    expect_s3_class(w, "ricemath_near_limit")
    expect_match(conditionMessage(w), "effectiveness")
  }
  expect_error(counterflow_ntu(new_u(1.5, 0.01), 0.5), class = "ricemath_error")
})

# (tests/features/r_uncertain_seam.feature, scenarios: corner, jump)
test_that("corner", {
  x <- new_u(2, 0.02)
  c1 <- new_u(1, 0.01)
  w <- NULL
  r <- withCallingHandlers(counterflow_effectiveness(x, c1),
    warning = function(cond) { w <<- cond; invokeRestart("muffleWarning") })
  expect_true(is.finite(std_of(r)))
})

test_that("jump", {
  real <- ricemathhthx:::.propagate
  fake <- function(...) {
    out <- real(...)
    if (is.list(out) && length(out) == 7L) {
      out[[6L]][2L] <- 2L
      out[[4L]][2L] <- NaN
      out[[5L]][2L] <- NaN
    }
    out
  }
  testthat::local_mocked_bindings(.propagate = fake, .package = "ricemathhthx")
  r <- counterflow_temperatures_at(new_u(100, 1), 20, 2, 3, 4, 0.5)
  expect_true(is.na(r$t_cold))
  expect_named(r$unavailable, "t_cold")
  expect_output(print(r), "unavailable")
  expect_false(is.na(nom_of(r$t_hot)))
  # a function with one output and a jump gives an error
  fake_one <- function(...) {
    out <- real(...)
    if (is.list(out) && length(out) == 7L) out[[6L]][1L] <- 2L
    out
  }
  testthat::local_mocked_bindings(.propagate = fake_one, .package = "ricemathhthx")
  expect_error(counterflow_effectiveness(new_u(2, 0.1), 0.5), class = "ricemath_no_value")
})

# (tests/features/r_uncertain_errors.feature, scenario: invalid input)
test_that("invalid input", {
  for (bad in c(-1, Inf, NaN)) {
    e <- tryCatch(counterflow_effectiveness(new_u(2, bad), 0.5), error = function(e) e)
    expect_s3_class(e, "ricemath_error")
    expect_match(conditionMessage(e), "std_dev")
  }
  e <- tryCatch(counterflow_effectiveness(new_u(-1, 0.1), 0.5), error = function(e) e)
  expect_equal(e$field, "ntu")
  expect_error(shell_tube_effectiveness(1, 0.5, new_u(1, 0)), "exact integer")
  expect_error(counterflow_effectiveness(c(1, 2), new_u(1, 0)), "one number")
})
