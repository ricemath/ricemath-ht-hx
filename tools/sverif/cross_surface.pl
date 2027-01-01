# Copyright (c) 2026 Kevin J. Rice
package main;
use 5.020;
use strict;
use warnings;
use Replay qw(read_results call_row);
my ( $rows, $end ) = read_results( $ENV{RICEMATH_SVERIF_CALLS} );
for my $row ( @{$rows} ) {
    my @got  = call_row($row);
    my @want = @{$row}{qw(status field expected)};
    die "$row->{at}: got [@got], want [@want]\n" if "@got" ne "@want";
}
die "call count differs\n" if scalar @{$rows} != $end;
print "Perl cross-surface: $end calls, exact status, field and bits\n";
