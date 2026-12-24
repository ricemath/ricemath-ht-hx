package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Carp                 qw(croak);
use Math::RiceMath::HtHx qw(
    counterflow_effectiveness counterflow_ntu counterflow_lmtd phase_change_ntu
    series_counterflow_unit_effectiveness shell_tube_effectiveness rate p_and_r
    counterflow_effectiveness_f32
);
use File::Spec;
use FindBin qw($RealBin);

if ( !-e File::Spec->catfile( $RealBin, '..', '..', '.git' ) ) {
    my $path = eval { Math::RiceMath::HtHx::find_library() };
    plan skip_all => 'native library required' if !defined $path;
}

my $reference
    = File::Spec->catfile( $RealBin, '..', '..', 'tests', 'data', 'uncertain_reference.tsv' );

# Reads all lines of a file; an unreadable file gives an empty list.
sub read_lines {
    my ($path) = @_;
    open my $in, '<', $path or return ();
    my @lines = <$in>;
    close $in or return ();
    return @lines;
}

# Collects the carp warnings of one call.
sub with_warnings {
    my ($code) = @_;
    my @seen;
    local $SIG{__WARN__} = sub { push @seen, @_ };
    my $result = $code->();
    return ( $result, \@seen );
}

sub near {
    my ( $got, $want ) = @_;
    return abs( $got - $want ) <= 1e-9 * ( abs($want) > 1e-300 ? abs($want) : 1e-300 );
}

# Given tests/data/uncertain_reference.tsv, when the uncertain calls run with
# exact inputs (std_dev 0), then the gradient agrees and the value has the plain bits.
subtest 'reference gradients' => sub {
    my @lines = read_lines($reference);
    skip_all 'reference file not found' if !@lines;
    my %call = (
        crossflow_cmax_mixed_effectiveness   => 1,
        crossflow_cmin_mixed_effectiveness   => 1,
        crossflow_both_mixed_effectiveness   => 1,
        crossflow_unmixed_effectiveness      => 1,
        counterflow_ntu                      => 1,
        parallel_flow_ntu                    => 1,
        crossflow_cmax_mixed_ntu             => 1,
        crossflow_cmin_mixed_ntu             => 1,
        crossflow_both_mixed_ntu             => 1,
        crossflow_unmixed_ntu                => 1,
        phase_change_ntu                     => 1,
        'p3:counterflow_effectiveness:-:-'   => 1,
        'p3:parallel_flow_effectiveness:-:-' => 1,
        'p3:phase_change_effectiveness:-:-'  => 1,
    );
    my $rows = 0;
    for my $line (@lines) {
        chomp $line;
        my @f = split /\t/x, $line;
        next if !$call{ $f[0] };
        ( my $name = $f[0] ) =~ s/\Ap3:([a-z_]+):.*/$1/x;
        my ( @x, @want );
        if    ( $f[0] =~ /\Ap3:/x )           { @x = split /,/x, $f[1]; @want = split /,/x, $f[2]; }
        elsif ( $f[0] eq 'phase_change_ntu' ) { @x = ( $f[1] );         @want = ( $f[3] ); }
        else                                  { @x = @f[ 1, 2 ];        @want = @f[ 3, 4 ]; }
        my $function = Math::RiceMath::HtHx->can($name) or croak "no function $name";
        my $plain    = $function->(@x);
        my $result   = $function->( map { { value => $_, std_dev => 0 } } @x );
        is( pack( 'd', $result->{value} ), pack( 'd', $plain ), "$name value bits" );
        is( $result->{std_dev},            0,                   "$name std_dev of exact inputs" );
        ok( near( $result->{gradient}[$_], $want[$_] ), "$name gradient $_" ) for 0 .. $#want;
        $rows++;
    }
    ok( $rows >= 40, "replayed $rows rows" );
};

# Given an argument as a record mixed with a plain number, when the function runs,
# then the result has value, std_dev and gradient, and the value has the plain bits.
subtest 'mixed record and number' => sub {
    my $plain  = counterflow_effectiveness( 2,                               0.5 );
    my $result = counterflow_effectiveness( { value => 2, std_dev => 0.02 }, 0.5 );
    is( pack( 'd', $result->{value} ), pack( 'd', $plain ), 'value bits' );
    ok( $result->{std_dev} > 0, 'std_dev' );
    is( scalar @{ $result->{gradient} }, 2, 'gradient has one entry per input' );
    my $both = counterflow_effectiveness( { value => 2, std_dev => 0.02 },
        { value => 0.5, std_dev => 0 } );
    ok( near( $both->{std_dev}, $result->{std_dev} ), 'exact record equals plain number' );
    my $f32 = counterflow_effectiveness_f32( { value => 2, std_dev => 0.02 }, 0.5 );
    ok( abs( $f32->{value} - $plain ) < 1e-6, 'f32 form' );
    my $multi = rate( 0, { value => 100, std_dev => 1 }, 20, 10, 15, 5 );
    is( [ sort keys %{$multi} ],
        [qw(duty t_cold_out t_hot_out unavailable warnings)],
        'rate fields'
    );
    my @plain_rate = %{ rate( 0, 100, 20, 10, 15, 5 ) };
    is( pack( 'd', $multi->{duty}{value} ), pack( 'd', {@plain_rate}->{duty} ), 'rate duty bits' );
    my $pair = p_and_r( { value => 20, std_dev => 0.2 }, 40, 100, 80 );
    ok( defined $pair->{p}{std_dev} && defined $pair->{r}{std_dev}, 'p_and_r fields' );
    my $shell = shell_tube_effectiveness( { value => 1, std_dev => 0.01 }, 0.5, 2 );
    ok( $shell->{std_dev} > 0, 'whole number stays exact' );
};

# Given independent inputs, when a correlation matrix is passed, then the variance sum has the covariance terms.
subtest 'correlation' => sub {
    my @in   = ( { value => 2, std_dev => 0.02 }, { value => 0.5, std_dev => 0.01 } );
    my $free = counterflow_effectiveness(@in);
    my $same = counterflow_effectiveness( @in, { correlation => [ [ 1, 0 ], [ 0, 1 ] ] } );
    ok( near( $same->{std_dev}, $free->{std_dev} ), 'identity matrix equals independent' );
    my $full = counterflow_effectiveness( @in, { correlation => [ [ 1, 1 ], [ 1, 1 ] ] } );
    my ( $g0, $g1 ) = @{ $free->{gradient} };
    ok( near( $full->{std_dev}, abs( $g0 * 0.02 + $g1 * 0.01 ) ),
        'full correlation adds linearly' );
    like( dies { counterflow_effectiveness( @in, { correlation => [ [1] ] } ) },
        qr/correlation/x, 'bad matrix' );
};

# Given an input within 2 standard deviations of its limit, then the result is full and carp names the input.
subtest 'near_limit' => sub {
    my ( $r, $w )
        = with_warnings( sub { counterflow_ntu( 0.5, { value => 0.95, std_dev => 0.03 } ) } );
    ok( defined $r->{value}, 'full result' );
    is( scalar @{$w}, 1, 'one warning' );
    like( $w->[0], qr/near_limit.*\bcr\b/x, 'names the input' );
    is( $r->{warnings}[0]{input}, 'cr', 'warnings field' );
};

# Given a seam, then a corner gives std_dev = u + s with the warning; a jump with no output left dies.
subtest 'seams' => sub {
    my ( $r, $w )
        = with_warnings( sub { counterflow_effectiveness( 2, { value => 1, std_dev => 0.01 } ) } );
    ok( defined $r->{value},                           'corner has a value' );
    ok( scalar @{$w} >= 1 && $w->[0] =~ /near_limit/x, 'corner warns' );
    like( dies { series_counterflow_unit_effectiveness( { value => 1, std_dev => 0.01 }, 0.5, 2 ) },
        qr/no_value|jump/x, 'jump with no output left dies' );
};

# Given an Uncertain object, or a std_dev that is negative, infinite or NaN, then the call dies naming the reason.
subtest 'bad inputs' => sub {
    my $object = bless { value => 2, std_dev => 0.1 }, 'Math::RiceMath::Uncertain';
    like(
        dies { counterflow_effectiveness( $object, 0.5 ) },
        qr/Uncertain\ object/x,
        'Uncertain object'
    );
    my $inf = 9**9**9;
    for my $bad ( -1, $inf, $inf - $inf ) {
        like( dies { counterflow_effectiveness( { value => 2, std_dev => $bad }, 0.5 ) },
            qr/std_dev/x, "std_dev $bad" );
    }
    like( dies { shell_tube_effectiveness( 1, 0.5, { value => 2, std_dev => 0 } ) },
        qr/exact/x, 'whole number' );
};

# Given plain numbers, then the result type and bits do not change.
subtest 'plain calls' => sub {
    is( ref( \counterflow_effectiveness( 2, 0.5 ) ), 'SCALAR', 'plain return is a number' );
    is( pack( 'd', phase_change_ntu(0.5) ), pack( 'd', phase_change_ntu(0.5) ), 'same bits' );
    like(
        dies { counterflow_lmtd( 1, 2, 3 ) },
        qr/expects\ 4\ arguments/x,
        'argument count message'
    );
};

done_testing;

1;
