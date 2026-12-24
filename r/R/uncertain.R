# Uncertain-number path of the public functions.
#
# The plain path does not come here. Only when an argument is not a number and has the S3
# class `uncertain` does a function call .uncertain_call(). The package imports no
# uncertainty package: it knows the class name and the accessors nominal(), std_dev() and,
# when the class has it, covariance(). The result is made with the operators of the class:
# value + sum of g[i] * (x[i] - nominal(x[i])).

.exact_inputs <- c("arrangement", "shell_passes", "units")
.unavailable_kind <- 2L
.near_limit_kind <- 1L

# Find an accessor of the class. It is looked up when it is needed, not imported.
.accessor <- function(name) get0(name, envir = environment(), mode = "function")

.number_of <- function(f, x, what) {
  v <- tryCatch(f(x), error = function(e) NULL)
  if (!(is.numeric(v) || is.logical(v)) || length(v) != 1L) {
    stop(sprintf("%s: the accessor must give one number", what), call. = FALSE)
  }
  as.numeric(v)
}

# Row-major correlation matrix from the covariance function of the class, or NULL.
.correlation <- function(xs, us) {
  cov <- .accessor("covariance")
  if (is.null(cov)) return(NULL)
  n <- length(xs)
  rows <- diag(1, n)
  found <- FALSE
  for (i in seq_len(n)) for (j in seq_len(n)) {
    if (i != j && !is.null(xs[[i]]) && !is.null(xs[[j]]) && us[[i]] > 0 && us[[j]] > 0) {
      c_ij <- tryCatch(as.numeric(cov(xs[[i]], xs[[j]])), error = function(e) NULL)
      if (!is.null(c_ij) && length(c_ij) == 1L && is.finite(c_ij)) {
        rows[i, j] <- c_ij / (us[[i]] * us[[j]])
        found <- TRUE
      }
    }
  }
  if (found) as.numeric(t(rows)) else NULL
}

# sqrt(sum over i,j of g[i] g[j] u[i] u[j] r[i][j])
.linear_std <- function(g, us, rows) {
  n <- length(g)
  r <- if (is.null(rows)) diag(1, n) else matrix(rows, n, n, byrow = TRUE)
  sqrt(max(sum(outer(g * us, g * us) * r), 0))
}

.uncertain_call <- function(index, single, args, name) {
  inputs <- strsplit(strsplit(.spec[[index + 1L]], "|", fixed = TRUE)[[1L]][[2L]], ",", fixed = TRUE)[[1L]]
  nom <- .accessor("nominal")
  sdf <- .accessor("std_dev")
  if (is.null(nom) || is.null(sdf)) {
    stop("an uncertain input needs the functions nominal() and std_dev()", call. = FALSE)
  }
  xs <- list(); vals <- numeric(0); stds <- numeric(0); ints <- numeric(0); real <- character(0)
  for (k in seq_along(inputs)) {
    x <- args[[k]]
    if (inputs[[k]] %in% .exact_inputs) {
      if (inherits(x, "uncertain")) {
        stop(sprintf("%s: an uncertain number is not allowed here; use an exact integer",
                     inputs[[k]]), call. = FALSE)
      }
      if (!(is.numeric(x) || is.logical(x)) || length(x) != 1L) {
        stop("each input must be one number", call. = FALSE)
      }
      ints <- c(ints, as.numeric(x))
    } else if (inherits(x, "uncertain")) {
      xs <- c(xs, list(x))
      vals <- c(vals, .number_of(nom, x, "nominal"))
      stds <- c(stds, .number_of(sdf, x, "std_dev"))
      real <- c(real, inputs[[k]])
    } else if ((is.numeric(x) || is.logical(x)) && length(x) == 1L) {
      xs <- c(xs, list(NULL))
      vals <- c(vals, as.numeric(x))
      stds <- c(stds, 0)
      real <- c(real, inputs[[k]])
    } else if (length(x) > 1L && (is.numeric(x) || is.logical(x))) {
      stop(sprintf("%s: expected one number, got a vector of length %d", inputs[[k]], length(x)),
           call. = FALSE)
    } else {
      stop("each input must be one number", call. = FALSE)
    }
  }
  rows <- .correlation(xs, stds)
  out <- .propagate(as.integer(index), as.logical(single), ints, vals, stds, rows)
  if (out[[1L]] != 0L) stop(.ricemath_error(out[[1L]], out[[2L]], out[[3L]]))
  names_out <- .result_names(name)
  if (is.null(names_out)) names_out <- name
  m <- length(names_out)
  n <- length(vals)
  results <- vector("list", m)
  unavailable <- list()
  for (k in seq_len(m)) {
    note <- out[[6L]][[k]]
    if (note %% 256L == .unavailable_kind) {
      unavailable[[names_out[[k]]]] <- .Call(rm_r_note_text, note)
      results[[k]] <- NA_real_
      next
    }
    g <- out[[7L]][(k - 1L) * n + seq_len(n)]
    scale <- 1
    if (note %% 256L == .near_limit_kind) {
      position <- note %/% 256L
      who <- if (position >= 1L && position <= n) real[[position]] else name
      warning(structure(class = c("ricemath_near_limit", "warning", "condition"),
                        list(message = sprintf("%s: input %s is near a limit", name, who),
                             call = NULL, input = who)))
      u <- .linear_std(g, stds, rows)
      scale <- if (u > 0) out[[5L]][[k]] / u else 1
    }
    result <- out[[4L]][[k]]
    for (i in seq_len(n)) {
      if (!is.null(xs[[i]])) result <- result + (g[[i]] * scale) * (xs[[i]] - nom(xs[[i]]))
    }
    results[[k]] <- result
  }
  if (length(unavailable) == m) {
    reason <- substr(paste(paste0(names(unavailable), ": ", unlist(unavailable)), collapse = "; "), 1L, 127L)
    stop(.ricemath_error(2L, "output", reason))
  }
  if (m == 1L) return(results[[1L]])
  names(results) <- names_out
  structure(c(results, list(unavailable = unavailable)), class = "ricemath_uncertain_result")
}

# One place that calls the C entry point, so a test can replace it.
.propagate <- function(index, single, ints, vals, stds, rows) {
  .Call(rm_r_propagate, index, single, ints, vals, stds, rows)
}

#' Print a result with an uncertain value in each field.
#' @export
print.ricemath_uncertain_result <- function(x, ...) {
  cat("<ricemath uncertain result>\n")
  for (nm in setdiff(names(x), "unavailable")) {
    cat(nm, ": ", sep = "")
    print(x[[nm]], ...)
  }
  for (nm in names(x$unavailable)) cat("unavailable ", nm, ": ", x$unavailable[[nm]], "\n", sep = "")
  invisible(x)
}
