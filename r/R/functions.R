# Public functions of the package. Each calls the C library through one .Call entry point.
# Temperatures use one unit; capacity rates and UA use one consistent set; the package
# does not convert units. The function numbers follow the order of the table below.

.kinds <- c("ok", "invalid_input", "no_value", "no_convergence", "null_pointer", "panic",
            "unknown_error")

#' Arrangement codes for the functions that take an `arrangement` input.
#' @export
arrangement_codes <- c(counterflow = 0L, parallel_flow = 1L, shell_tube = 2L,
                       crossflow_unmixed = 3L, crossflow_cmax_mixed = 4L,
                       crossflow_cmin_mixed = 5L, crossflow_both_mixed = 6L)

# name | inputs | result names (empty: one number)
.spec <- c(
  "crossflow_cmax_mixed_effectiveness|ntu,cr",
  "crossflow_cmin_mixed_effectiveness|ntu,cr",
  "crossflow_both_mixed_effectiveness|ntu,cr",
  "crossflow_cmax_mixed_ntu|effectiveness,cr",
  "crossflow_cmin_mixed_ntu|effectiveness,cr",
  "crossflow_both_mixed_peak|cr",
  "crossflow_both_mixed_ntu|effectiveness,cr",
  "crossflow_unmixed_effectiveness|ntu,cr",
  "crossflow_unmixed_effectiveness_approx|ntu,cr",
  "crossflow_unmixed_ntu|effectiveness,cr",
  "counterflow_ntu|effectiveness,cr",
  "parallel_flow_ntu|effectiveness,cr",
  "phase_change_ntu|effectiveness",
  "shell_tube_correction_factor|p,r,shell_passes",
  "shell_tube_max_p|r,shell_passes",
  "correction_factor|arrangement,shell_passes,p,r",
  "log_mean_temperature_difference|dt_a,dt_b",
  "counterflow_lmtd|t_hot_in,t_hot_out,t_cold_in,t_cold_out",
  "parallel_flow_lmtd|t_hot_in,t_hot_out,t_cold_in,t_cold_out",
  "p_and_r|t_in,t_out,t_other_in,t_other_out",
  "mean_temperature_difference|arrangement,shell_passes,t_hot_in,t_hot_out,t_cold_in,t_cold_out",
  "ua_from_temperatures|arrangement,shell_passes,t_hot_in,t_hot_out,t_cold_in,t_cold_out,duty",
  "shell_tube_effectiveness|ntu,cr,shell_passes",
  "shell_tube_ntu|effectiveness,cr,shell_passes",
  "series_counterflow_effectiveness|unit_effectiveness,cr,units",
  "series_counterflow_unit_effectiveness|effectiveness,cr,units",
  "series_parallel_effectiveness|unit_effectiveness,cr,units",
  "series_parallel_unit_effectiveness|effectiveness,cr,units",
  "counterflow_effectiveness|ntu,cr",
  "parallel_flow_effectiveness|ntu,cr",
  "phase_change_effectiveness|ntu",
  "counterflow_temperatures_at|t_hot_in,t_cold_in,c_hot,c_cold,ua,z",
  "parallel_flow_temperatures_at|t_hot_in,t_cold_in,c_hot,c_cold,ua,z",
  "effectiveness|arrangement,shell_passes,ntu,cr",
  "rate|arrangement,shell_passes,t_hot_in,t_cold_in,c_hot,c_cold,ua",
  "ntu|arrangement,shell_passes,effectiveness,cr",
  "size_ua|arrangement,shell_passes,t_hot_in,t_cold_in,c_hot,c_cold,duty",
  "crossflow_both_mixed_correction_factor|p,r",
  "shell_f_p|ntu1,r",
  "shell_f_ntu1|p,r",
  "shell_f_correction_factor|p,r",
  "shell_j_p|ntu1,r",
  "shell_j_ntu1|p,r",
  "shell_j_correction_factor|p,r",
  "shell_x_p|ntu1,r",
  "shell_x_ntu1|p,r",
  "shell_x_correction_factor|p,r",
  "shell_j2_p|ntu1,r",
  "shell_j2_ntu1|p,r",
  "shell_j2_correction_factor|p,r"
)

.result_names <- function(name) {
  switch(name,
    crossflow_both_mixed_peak = c("ntu", "effectiveness"),
    p_and_r = c("p", "r"),
    counterflow_temperatures_at = , parallel_flow_temperatures_at = c("t_hot", "t_cold"),
    rate = c("duty", "t_hot_out", "t_cold_out"),
    NULL)
}

# Build the error that a status makes. It carries the status, kind, field and reason.
.ricemath_error <- function(status, field, reason) {
  kind <- .kinds[(status %% 256L) + 1L]
  if (is.na(kind)) kind <- "unknown_error"
  where <- if (nzchar(field)) paste0(": ", field) else ""
  why <- if (nzchar(reason)) paste0(": ", reason) else ""
  structure(
    class = c(paste0("ricemath_", kind), "ricemath_error", "error", "condition"),
    list(message = paste0(kind, where, why), call = NULL, status = as.integer(status),
         kind = kind, field = field, reason = reason))
}

# Call the C library. Returns list(status, field, reason, values) and never stops on a bad input.
.native <- function(index, single, args) {
  uncertain <- FALSE
  values <- vapply(args, function(x) {
    if (!(is.numeric(x) || is.logical(x)) || length(x) != 1L) {
      # Only here, after the plain path found a non-number, is the class looked at.
      if (inherits(x, "uncertain")) {
        uncertain <<- TRUE
        return(NA_real_)
      }
      stop("each input must be one number", call. = FALSE)
    }
    as.numeric(x)
  }, numeric(1))
  if (uncertain) return(NULL)
  .Call(rm_r_call, as.integer(index), as.logical(single), unname(values))
}

.run <- function(index, single, args, name) {
  out <- .native(index, single, args)
  if (is.null(out)) return(.uncertain_call(index, single, args, name))
  if (out[[1L]] != 0L) stop(.ricemath_error(out[[1L]], out[[2L]], out[[3L]]))
  names(out[[4L]]) <- .result_names(name)
  out[[4L]]
}

.make <- function(index, name, inputs, single) {
  f <- function() NULL
  formals(f) <- stats::setNames(rep(list(quote(expr = )), length(inputs)), inputs)
  call_args <- as.call(c(list(as.name("list")), lapply(inputs, as.name)))
  body(f) <- bquote(.run(.(index), .(single), .(call_args), .(name)))
  f
}

for (.i in seq_along(.spec)) {
  .parts <- strsplit(.spec[[.i]], "|", fixed = TRUE)[[1L]]
  .inputs <- strsplit(.parts[[2L]], ",", fixed = TRUE)[[1L]]
  assign(.parts[[1L]], .make(.i - 1L, .parts[[1L]], .inputs, FALSE))
  assign(paste0(.parts[[1L]], "_f32"), .make(.i - 1L, .parts[[1L]], .inputs, TRUE))
}
rm(.i, .parts, .inputs)

#' Version of the C library that the package calls.
#' @export
hx_version <- function() .Call(rm_r_version)
