# Given a valid input, when a public function is called, then it gives the known result.
test_that("counterflow effectiveness gives the known value", {
  expect_equal(counterflow_effectiveness(2, 0.5), 0.7745997, tolerance = 1e-6)
  expect_equal(counterflow_effectiveness_f32(2, 0.5), 0.7745997, tolerance = 1e-5)
})

test_that("a function with several results gives a named vector", {
  r <- rate(arrangement_codes[["counterflow"]], 1, 100, 20, 2, 3, 4)
  expect_named(r, c("duty", "t_hot_out", "t_cold_out"))
  expect_equal(unname(r[["duty"]]), 118.368, tolerance = 1e-5)
  expect_named(p_and_r(100, 60, 20, 50), c("p", "r"))
})

test_that("the version of the C library is a text", {
  expect_type(hx_version(), "character")
})

# Given an input the C library rejects, when a function is called, then the caller gets an
# error that names the input, and the process goes on.
test_that("a bad input is an error that names the input", {
  e <- tryCatch(counterflow_effectiveness(-1, 0.5), error = function(e) e)
  expect_s3_class(e, "ricemath_invalid_input")
  expect_s3_class(e, "ricemath_error")
  expect_equal(e$field, "ntu")
  expect_equal(e$status, 1L + 256L)
  expect_match(conditionMessage(e), "ntu")
})

test_that("NaN, NA and non-whole integer inputs are errors, not stops of the process", {
  expect_error(counterflow_effectiveness(NaN, 0.5), class = "ricemath_error")
  expect_error(counterflow_effectiveness(NA_real_, 0.5), class = "ricemath_error")
  expect_error(shell_tube_effectiveness(1, 0.5, 1.5), class = "ricemath_invalid_input")
  expect_error(shell_tube_effectiveness(1, 0.5, -1), class = "ricemath_invalid_input")
  expect_error(effectiveness(99, 1, 1, 0.5), class = "ricemath_error")
  expect_error(counterflow_effectiveness(Inf, 0.5), class = "ricemath_error")
})

test_that("a wrong kind of input is an ordinary R error", {
  expect_error(counterflow_effectiveness("a", 0.5), "one number")
  expect_error(counterflow_effectiveness(c(1, 2), 0.5), "one number")
  expect_error(counterflow_effectiveness(1))
})
