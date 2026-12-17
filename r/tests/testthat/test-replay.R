# Given the results file of the repository, when each line is replayed through the
# package, then status, detail field and result bits equal the line.
results <- Sys.getenv("RICEMATH_HT_HX_RESULTS")

hex_to_double <- function(hex) {
  hex <- sprintf("%016s", hex)
  hex <- gsub(" ", "0", hex, fixed = TRUE)
  bytes <- as.raw(strtoi(substring(hex, seq(1, 15, 2), seq(2, 16, 2)), 16L))
  readBin(rev(bytes), "double", size = 8L, endian = "little")
}

double_to_hex <- function(x) {
  paste(rev(as.character(writeBin(x, raw(), size = 8L, endian = "little"))), collapse = "")
}

test_that("the results file is named and readable", {
  expect_true(nzchar(results), info = "set RICEMATH_HT_HX_RESULTS to the results file")
  expect_true(file.exists(results))
})

test_that("every line of the results file replays equal", {
  skip_if(!nzchar(results) || !file.exists(results), "no results file")
  lines <- readLines(results)
  end <- grep("^END ", lines)
  expect_length(end, 1L)
  rows <- strsplit(lines[grepl("^R\t", lines)], "\t", fixed = TRUE)
  expect_equal(length(rows), as.integer(sub("^END ", "", lines[end])))
  seen <- character()
  differences <- character()
  for (row in rows) {
    single <- row[[2L]] == "f32"
    index <- as.integer(row[[3L]])
    seen <- c(seen, paste(row[[2L]], index))
    args <- vapply(strsplit(row[[5L]], ",", fixed = TRUE)[[1L]], hex_to_double, numeric(1),
                   USE.NAMES = FALSE)
    got <- ricemathhthx:::.native(index, single, as.list(args))
    field <- if (nzchar(got[[2L]])) got[[2L]] else "-"
    bits <- if (got[[1L]] == 0L) paste(vapply(got[[4L]], double_to_hex, character(1)), collapse = ",") else "-"
    want <- c(as.integer(row[[7L]]), row[[8L]], row[[6L]])
    have <- c(got[[1L]], field, bits)
    if (!identical(as.character(have), as.character(want))) {
      differences <- c(differences, paste(row[[4L]], "got", paste(have, collapse = " "),
                                          "want", paste(want, collapse = " ")))
    }
  }
  expect_equal(head(differences, 10L), character())
  expected <- c(paste("f64", 0:36), paste("f32", 0:36))
  expect_equal(setdiff(expected, seen), character())
})
