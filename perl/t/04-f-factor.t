package main;
use 5.020;
use strict;
use warnings;
use autodie;
use English qw(-no_match_vars);
use Test2::V0;
use Math::RiceMath::HtHx ();
use File::Spec;
use FindBin qw($RealBin);

my $root = File::Spec->catdir( $RealBin, '..', '..' );
plan skip_all => 'repository checkout required' if !-e File::Spec->catfile( $root, '.git' );
plan skip_all => 'native library required'
    if !defined eval { Math::RiceMath::HtHx::find_library() };

my $double_epsilon = 2**-52;
my $single_epsilon = 2**-23;

sub rows {
    my ($file) = @_;
    open my $handle, '<', File::Spec->catfile( $root, 'tests', 'data', $file );
    my @lines = grep { !/^[#]/x && !/^function/x } map { chomp; $_ } <$handle>;
    close $handle;
    return map { [ split /\t/x, $_, -1 ] } @lines;
}

sub call {
    my ( $name, @arguments ) = @_;
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Call a name from the fixed function table.
    return &{"Math::RiceMath::HtHx::$name"}(@arguments);
}

# Given the generator reference rows, when each shell function runs, then it is within the bound
# that the Rust tests use (tests/shell_f_h.rs and tests/shell_j_x.rs).
for my $file (qw(shell_f_h.tsv shell_j_x.tsv)) {
    for my $single ( 0, 1 ) {
        my ( $count, $bad ) = ( 0, 0 );
        for my $row ( rows($file) ) {
            my ( $name, $first, $second, $o, $k ) = @{$row};
            my $bound;
            if ($single) {
                if ( $name eq 'shell_j2_p' ) { $bound = 2e-3 * _max( abs $o, 1e-2 ) if $k <= 2000; }
                elsif ( $name =~ /_p\z/x ) { $bound = 1e-3 * _max( abs $o, 1e-6 ); }
            }
            else {
                $bound = $k * $double_epsilon * _max( abs $o, $name eq 'shell_j2_p' ? 1e-3 : 0 );
            }
            next if !defined $bound;
            my $got = call( $name . ( $single ? '_f32' : q{} ), $first, $second );
            $bad++ if abs( $got - $o ) > $bound;
            $count++;
        }
        ok( $count > 50, "$file " . ( $single ? 'f32' : 'f64' ) . ' rows replayed' );
        is( $bad, 0, "$file " . ( $single ? 'f32' : 'f64' ) . ' rows within bound' );
    }
}

# Given the both-mixed F rows, when called, then a value or a named error matches.
for my $single ( 0, 1 ) {
    my $epsilon = $single ? $single_epsilon : $double_epsilon;
    my $name    = 'crossflow_both_mixed_correction_factor' . ( $single ? '_f32' : q{} );
    my ( $count, $bad ) = ( 0, 0 );
    for my $row ( rows( $single ? 'both_mixed_f_f32.tsv' : 'both_mixed_f.tsv' ) ) {
        my ( undef, undef, $p, $r, $error, $o ) = @{$row};
        my $got = eval { call( $name, $p, $r ) };
        if ( $error eq q{-} ) {
            $bad++ if !defined $got || abs( $got - $o ) > 4096 * $epsilon * $o;
        }
        else {
            my $class = 'Math::RiceMath::HtHx::Error::' . ( $error =~ /\ANoValue/x ? 'NoValue' : 'InvalidInput' );
            $bad++ if defined $got || !ref $EVAL_ERROR || !$EVAL_ERROR->isa($class);
        }
        $count++;
    }
    ok( $count >= 20, "$name rows replayed" );
    is( $bad, 0, "$name rows agree" );
}

sub _max { return $_[0] > $_[1] ? $_[0] : $_[1]; }

done_testing;
1;
