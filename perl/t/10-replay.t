package main;
use 5.020;
use strict;
use warnings;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Test2::V0;
use Replay qw(results_path read_results call_row);

# Given RICEMATH_HT_HX_RESULTS unset, when the path is read, then it dies naming the variable.
like( dies { results_path(undef) }, qr/RICEMATH_HT_HX_RESULTS/sx, 'unset variable is named' );

# Given the results file, when each R line is replayed, then status, bits and field are equal.
my $path = results_path( $ENV{RICEMATH_HT_HX_RESULTS} );
my ( $rows, $end ) = read_results($path);
my ( @differences, %seen );
for my $row ( @{$rows} ) {
    $seen{"$row->{type}:$row->{fn}"} = 1;
    my @got  = call_row($row);
    my @want = ( $row->{status}, $row->{field}, $row->{expected} );
    next if "@got" eq "@want";
    push @differences, "$row->{at} fn $row->{fn} $row->{type}: got [@got] want [@want]";
}
note "replayed $_" for scalar(@{$rows}) . ' lines';
note $_ for @differences[ 0 .. ( $#differences < 9 ? $#differences : 9 ) ];
note 'differences: ' . scalar @differences;
is( \@differences, [], 'every R line has equal status, bits and detail field' );

# Given the file, when counted, then the R count equals END and every function has a line.
is( scalar @{$rows}, $end, 'R count equals END' );
my @missing = grep { !$seen{$_} } map { my $t = $_; map {"$t:$_"} 0 .. scalar( () = Replay::function_names() ) - 1 } qw(f64 f32);
is( \@missing, [], 'every function has a line in both precisions' );
done_testing;
