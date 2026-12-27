# Given the page r/README.md, when its examples run in order in one new environment, then each
# example runs without an error. The installation commands and the call-only blocks are not examples.
test_that("the examples of the R page run in order", {
  page <- test_path("..", "..", "README.md")
  expect_true(file.exists(page), info = "the R page r/README.md is missing")
  skip_if_not(file.exists(page))

  lines <- readLines(page, warn = FALSE)
  examples <- list()
  pending <- FALSE
  inside <- FALSE
  current <- character()
  for (line in lines) {
    if (!inside) {
      if (identical(line, "**Example:**")) {
        pending <- TRUE
      } else if (pending && identical(line, "```r")) {
        inside <- TRUE
        current <- character()
      } else if (nzchar(trimws(line)) && !startsWith(line, "```")) {
        pending <- FALSE
      }
    } else if (identical(line, "```")) {
      inside <- FALSE
      pending <- FALSE
      examples[[length(examples) + 1L]] <- paste(current, collapse = "\n")
    } else {
      current <- c(current, line)
    }
  }

  expect_gt(length(examples), 0L)

  env <- new.env(parent = globalenv())
  for (i in seq_along(examples)) {
    code <- examples[[i]]
    result <- tryCatch(
      {
        eval(parse(text = code, keep.source = FALSE), envir = env)
        NULL
      },
      error = function(e) conditionMessage(e)
    )
    expect_null(result, info = paste0("example ", i, " stopped:\n", code))
  }
})
