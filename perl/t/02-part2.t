package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::HtHx qw(crossflow_both_mixed_peak crossflow_both_mixed_ntu);

# Given a valid ratio, when the peak is requested, then it is a named result.
my $peak = crossflow_both_mixed_peak(0.5);
ok($peak->{ntu} > 0, 'peak NTU');
ok($peak->{effectiveness} > 0, 'peak effectiveness');
# Given zero effectiveness, when the inverse runs, then it returns zero.
is(crossflow_both_mixed_ntu(0, 0.5), 0, 'zero inverse');
done_testing;
1;
