package main;
use 5.020;
use strict;
use warnings;
use autodie;
use English qw(-no_match_vars);
use Test2::V0;
use Math::RiceMath::HtHx ();
use File::Spec;
use FindBin    qw($RealBin);
use List::Util qw(max);

my $root = File::Spec->catdir( $RealBin, '..', '..' );
plan skip_all => 'repository checkout required' if !-e File::Spec->catfile( $root, '.git' );
plan skip_all => 'native library required'
    if !defined eval { Math::RiceMath::HtHx::find_library() };

my $double_epsilon = 2**-52;
my $single_epsilon = 2**-23;

sub rows {
    my ($file) = @_;
    open my $handle, '<', File::Spec->catfile( $root, 'tests', 'data', $file );
    my @lines = grep { !/^[#]/x && !/^function/x } <$handle>;
    close $handle;
    chomp @lines;
    return map { [ split /\t/x, $_, -1 ] } @lines;
}

sub call_name {
    my ( $name, @arguments ) = @_;
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Call a name from the fixed function table.
    return &{"Math::RiceMath::HtHx::$name"}(@arguments);
}

sub shell_bound {
    my ( $single, $name, $o, $k ) = @_;
    if ( !$single ) {
        return $k * $double_epsilon * max( abs $o, $name eq 'shell_j2_p' ? 1e-3 : 0 );
    }
    if ( $name eq 'shell_j2_p' ) { return $k <= 2000 ? 2e-3 * max( abs $o, 1e-2 ) : undef; }
    return $name =~ /_p\z/x ? 1e-3 * max( abs $o, 1e-6 ) : undef;
}

sub check_shell {
    my ( $file,  $single ) = @_;
    my ( $count, $bad )    = ( 0, 0 );
    for my $row ( rows($file) ) {
        my ( $name, $arg_a, $arg_b, $o, $k ) = @{$row};
        my $bound = shell_bound( $single, $name, $o, $k );
        next if !defined $bound;
        my $got = call_name( $name . ( $single ? '_f32' : q{} ), $arg_a, $arg_b );
        $bad++ if abs( $got - $o ) > $bound;
        $count++;
    }
    my $label = "$file " . ( $single ? 'f32' : 'f64' );
    ok( $count > 50, "$label rows replayed" );
    is( $bad, 0, "$label rows within bound" );
    return;
}

sub mixed_bad {
    my ( $row, $name, $epsilon ) = @_;
    my ( undef, undef, $p, $r, $error, $o ) = @{$row};
    my $got = eval { call_name( $name, $p, $r ) };
    if ( $error eq q{-} ) { return !defined $got || abs( $got - $o ) > 4096 * $epsilon * $o; }
    my $class
        = 'Math::RiceMath::HtHx::Error::' . ( $error =~ /\ANoValue/x ? 'NoValue' : 'InvalidInput' );
    return defined $got || !ref $EVAL_ERROR || !$EVAL_ERROR->isa($class);
}

sub check_mixed {
    my ($single) = @_;
    my $epsilon  = $single ? $single_epsilon : $double_epsilon;
    my $name     = 'crossflow_both_mixed_correction_factor' . ( $single ? '_f32' : q{} );
    my @rows     = rows( $single ? 'both_mixed_f_f32.tsv' : 'both_mixed_f.tsv' );
    my $bad      = grep { mixed_bad( $_, $name, $epsilon ) } @rows;
    ok( @rows >= 20, "$name rows replayed" );
    is( $bad, 0, "$name rows agree" );
    return;
}

# Given the generator reference rows, when each shell function runs, then it is within the bound
# that the Rust tests use (tests/shell_f_h.rs and tests/shell_j_x.rs).
for my $file (qw(shell_f_h.tsv shell_j_x.tsv)) {
    check_shell( $file, $_ ) for 0, 1;
}

# Given the both-mixed F rows, when called, then a value or a named error matches.
check_mixed($_) for 0, 1;

done_testing;
1;
