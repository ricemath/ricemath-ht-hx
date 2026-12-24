function result = propagate(name, correlation, varargin)
% PROPAGATE Call a function with uncertain inputs and a correlation matrix.
% Usage: result = ricemath.hthx.propagate(name, correlation, arg1, arg2, ...)
% The arguments are those of ricemath.hthx.<name>. A scalar struct with the fields value and
% std_dev is an uncertain number; a plain number has std_dev 0. correlation is a square matrix
% over the real inputs in plain order, or [] for independent inputs.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_hthx_uncertain_call(name, correlation, varargin, 1);
end
