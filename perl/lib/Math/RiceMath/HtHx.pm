package Math::RiceMath::HtHx;
use 5.020;
use strict;
use warnings;
use Exporter       qw(import);
use Carp           qw(croak);
use File::Basename qw(dirname);
use Cwd            qw(abs_path);
use File::Spec;
use Math::RiceMath::HtHx::FFI;
our $VERSION = 'v0.1.1';
our @EXPORT_OK;
my $ffi;
my $repository_root
    = dirname( dirname( dirname( dirname( dirname( abs_path(__FILE__) ) ) ) ) );
my @functions = map { [ $_->[0], 'rm_hx_' . $_->[0], @{$_}[ 1 .. $#{$_} ] ] } (
    [ 'crossflow_cmax_mixed_effectiveness',     qw(ntu cr) ],
    [ 'crossflow_cmin_mixed_effectiveness',     qw(ntu cr) ],
    [ 'crossflow_both_mixed_effectiveness',     qw(ntu cr) ],
    [ 'crossflow_cmax_mixed_ntu',               qw(effectiveness cr) ],
    [ 'crossflow_cmin_mixed_ntu',               qw(effectiveness cr) ],
    [ 'crossflow_both_mixed_peak',              qw(cr) ],
    [ 'crossflow_both_mixed_ntu',               qw(effectiveness cr) ],
    [ 'crossflow_unmixed_effectiveness',        qw(ntu cr) ],
    [ 'crossflow_unmixed_effectiveness_approx', qw(ntu cr) ],
    [ 'crossflow_unmixed_ntu',                  qw(effectiveness cr) ],
    [ 'counterflow_ntu',                        qw(effectiveness cr) ],
    [ 'parallel_flow_ntu',                      qw(effectiveness cr) ],
    [ 'phase_change_ntu',                       qw(effectiveness) ],
    [ 'shell_tube_correction_factor',           qw(p r shell_passes) ],
    [ 'shell_tube_max_p',                       qw(r shell_passes) ],
    [ 'correction_factor',                      qw(arrangement p r) ],
    [ 'log_mean_temperature_difference',        qw(dt_a dt_b) ],
    [ 'counterflow_lmtd',                       qw(t_hot_in t_hot_out t_cold_in t_cold_out) ],
    [ 'parallel_flow_lmtd',                     qw(t_hot_in t_hot_out t_cold_in t_cold_out) ],
    [ 'p_and_r',                                qw(t_in t_out t_other_in t_other_out) ],
    [ 'mean_temperature_difference',            qw(a t_hot_in t_hot_out t_cold_in t_cold_out) ],
    [ 'ua_from_temperatures',                  qw(a t_hot_in t_hot_out t_cold_in t_cold_out duty) ],
    [ 'shell_tube_effectiveness',              qw(ntu cr shell_passes) ],
    [ 'shell_tube_ntu',                        qw(effectiveness cr shell_passes) ],
    [ 'series_counterflow_effectiveness',      qw(unit_effectiveness cr units) ],
    [ 'series_counterflow_unit_effectiveness', qw(effectiveness cr units) ],
    [ 'series_parallel_effectiveness',         qw(unit_effectiveness cr units) ],
    [ 'series_parallel_unit_effectiveness',    qw(effectiveness cr units) ],
    [ 'counterflow_effectiveness',             qw(ntu cr) ],
    [ 'parallel_flow_effectiveness',           qw(ntu cr) ],
    [ 'phase_change_effectiveness',            qw(ntu) ],
    [ 'counterflow_temperatures_at',           qw(t_hot_in t_cold_in c_hot c_cold ua z) ],
    [ 'parallel_flow_temperatures_at',         qw(t_hot_in t_cold_in c_hot c_cold ua z) ],
    [ 'effectiveness',                         qw(arrangement ntu cr) ],
    [ 'rate',                                  qw(arrangement t_hot_in t_cold_in c_hot c_cold ua) ],
    [ 'ntu',                                   qw(arrangement effectiveness cr) ],
    [ 'size_ua', qw(arrangement t_hot_in t_cold_in c_hot c_cold duty) ],
);

# Discovery is independent of FFI initialization so installation can be checked first.
sub library_names {
    my ($os) = @_;
    return qw(ricemath_ht_hx_capi.dll libricemath_ht_hx_capi.dll) if $os eq 'MSWin32';
    return ('libricemath_ht_hx_capi.dylib')                       if $os eq 'darwin';
    return ('libricemath_ht_hx_capi.so');
}

sub _alien_libraries {
    my @paths;
    my $available = eval { require Alien::RiceMath; @paths = Alien::RiceMath->dynamic_libs; 1; };
    return if !$available;
    return @paths;
}

sub _check_libraries {
    my @paths;
    my $available = eval {
        require FFI::CheckLib;
        @paths = FFI::CheckLib::find_lib( lib => 'ricemath_ht_hx_capi' );
        1;
    };
    return if !$available;
    return @paths;
}

sub _first_library {
    my ( $directories, $names ) = @_;
    for my $directory ( @{$directories} ) {
        next if ref $directory || !defined $directory || !length $directory;
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $directory, $name );
            return File::Spec->rel2abs($path) if -f $path;
        }
    }
    return;
}

sub _library_missing {
    my ( $override, @names ) = @_;
    Math::RiceMath::HtHx::Error::LibraryNotFound->throw(
        {         message => 'Library not found: RICEMATH_HT_HX_LIB='
                . ( defined $override ? $override : '(unset)' )
                . '; platform library='
                . join( ', ', @names )
                . '; get native archives at https://github.com/ricemath/ricemath-ht-hx/releases',
        }
    );
    return;
}

sub find_library {
    my @names    = library_names($^O);
    my $override = $ENV{RICEMATH_HT_HX_LIB};
    if ( defined $override && length $override ) {
        return File::Spec->rel2abs($override) if -f $override;
        return _library_missing( $override, @names );
    }
    for my $path ( _alien_libraries() ) {
        return File::Spec->rel2abs($path) if defined $path && -f $path;
    }
    my @share = map { File::Spec->catdir( $_, qw(auto share dist Math-RiceMath-HtHx) ) }
        grep { !ref $_ } @INC;
    my $path = _first_library( \@share, \@names );
    return $path if defined $path;
    for my $found ( _check_libraries() ) {
        return File::Spec->rel2abs($found) if defined $found && -f $found;
    }
    my $variable
        = $^O eq 'MSWin32' ? 'PATH'
        : $^O eq 'darwin'  ? 'DYLD_LIBRARY_PATH'
        :                    'LD_LIBRARY_PATH';
    my $separator   = $^O eq 'MSWin32' ? qr/;/x : qr/:/x;
    my @directories = (
        split( $separator, $ENV{$variable} // q{} ),
        qw(/usr/local/lib /usr/lib /opt/homebrew/lib)
    );
    $path = _first_library( \@directories, \@names );
    return $path if defined $path;
    $path
        = _first_library( [ File::Spec->catdir( $repository_root, qw(target release) ) ], \@names );
    return $path if defined $path;
    return _library_missing( $override, @names );
}

sub _argument_type {
    my ( $name, $scalar ) = @_;
    return 'uint32' if $name eq 'shell_passes' || $name eq 'units';
    return 'sint32' if $name eq 'arrangement'  || $name eq 'a';
    return $scalar;
}
my %record_kinds = (
    p_and_r                       => 'Pair',
    counterflow_temperatures_at   => 'Pair',
    parallel_flow_temperatures_at => 'Pair',
    rate                          => 'Rating',
    crossflow_both_mixed_peak     => 'Peak',
);

for my $row (@functions) {
    my ( $name, $c_name, @args ) = @{$row};
    for my $narrow ( 0, 1 ) {
        my $public       = $name . ( $narrow ? '_f32' : q{} );
        my $scalar       = $narrow ? 'float' : 'double';
        my $record_kind  = $record_kinds{$name} // q{};
        my $pair         = $record_kind eq 'Pair';
        my $rating       = $record_kind eq 'Rating';
        my $peak         = $record_kind eq 'Peak';
        my $structured   = length $record_kind;
        my $result_class = 'Math::RiceMath::HtHx::FFI::' . $record_kind . ( $narrow ? '32' : q{} );
        my $arranged     = $args[0] eq 'arrangement' || $args[0] eq 'a';
        my @types        = map { _argument_type( $_, $scalar ) } @args;
        splice @types, 1, 0, 'uint32' if $arranged;
        my $function;
        my $wrapper = sub {
            my @values = @_;
            if ( @values != @args ) { croak "$public expects " . scalar(@args) . " arguments\n"; }

            # An arrangement is a C code, or [code, shell_passes] for shell-and-tube.
            if ($arranged) {
                my $arrangement = shift @values;
                unshift @values,
                    ref $arrangement eq 'ARRAY' ? @{$arrangement} : ( $arrangement, 0 );
            }
            $ffi      //= Math::RiceMath::HtHx::FFI::load();
            $function //= $ffi->function(
                $c_name . ( $narrow ? '_f32' : q{} ),
                [   @types,
                    $structured ? "record($result_class)*" : "$scalar*",
                    'record(Math::RiceMath::HtHx::FFI::Detail)*'
                ],
                'sint32'
            );
            my $detail = Math::RiceMath::HtHx::FFI::Detail->new;
            my $out    = $structured ? $result_class->new : 0;
            my $status = $function->call( @values, $structured ? $out : \$out, $detail );
            if ($status) { Math::RiceMath::HtHx::Error->from_detail($detail)->throw; }
            return [ $out->first, $out->second ]                            if $pair;
            return { map { $_ => $out->$_ } qw(duty t_hot_out t_cold_out) } if $rating;
            return $peak ? { ntu => $out->ntu, effectiveness => $out->effectiveness } : $out;
        };
        {
            no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install only names from the fixed function table.
            *{$public} = $wrapper;
        }
        push @EXPORT_OK, $public;
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::HtHx - Heat exchanger calculations through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::HtHx qw(counterflow_ntu);
    my $ntu = counterflow_ntu(0.5, 0.5);

=head1 DESCRIPTION

Optional exports use dimensionless inputs. C<_f32> rounds and computes in
single precision. C<cr> is Cmin/Cmax in [0,1]; NTU is nonnegative.
Effectiveness is in [0,1], below the finite limit for inverse functions.

=head1 FUNCTIONS

Effectiveness uses NTU and C<cr>; inverses use effectiveness (both-mixed selects
the rising branch). Peak returns a hash; shell functions return F or maximum P
for nonnegative C<r> and a positive shell count.
C<correction_factor> accepts a C arrangement code (0 to 6), or C<[2, shell_passes]>
for shell-and-tube, and returns F. Both-mixed correction is unsupported.

Arrangement arguments accept a C code or C<[2, shell_passes]>.
C<p_and_r> returns C<[p, r]>; temperature profiles return C<[t_hot, t_cold]>.
C<rate> returns a hash with C<duty>, C<t_hot_out> and C<t_cold_out>.
Temperatures use one unit; capacity rates, UA and duty use consistent units.
Series counts are positive integers; profile position C<z> is in [0,1].

=over 4

=item crossflow_cmax_mixed_effectiveness(ntu, cr) / crossflow_cmax_mixed_effectiveness_f32

=item crossflow_cmin_mixed_effectiveness(ntu, cr) / crossflow_cmin_mixed_effectiveness_f32

=item crossflow_both_mixed_effectiveness(ntu, cr) / crossflow_both_mixed_effectiveness_f32

=item crossflow_cmax_mixed_ntu(effectiveness, cr) / crossflow_cmax_mixed_ntu_f32

=item crossflow_cmin_mixed_ntu(effectiveness, cr) / crossflow_cmin_mixed_ntu_f32

=item crossflow_both_mixed_peak(cr) / crossflow_both_mixed_peak_f32

=item crossflow_both_mixed_ntu(effectiveness, cr) / crossflow_both_mixed_ntu_f32

=item crossflow_unmixed_effectiveness(ntu, cr) / crossflow_unmixed_effectiveness_f32

=item crossflow_unmixed_effectiveness_approx(ntu, cr) / crossflow_unmixed_effectiveness_approx_f32

=item crossflow_unmixed_ntu(effectiveness, cr) / crossflow_unmixed_ntu_f32

=item counterflow_ntu(effectiveness, cr) / counterflow_ntu_f32

=item parallel_flow_ntu(effectiveness, cr) / parallel_flow_ntu_f32

=item phase_change_ntu(effectiveness) / phase_change_ntu_f32

=item shell_tube_correction_factor(p, r, shell_passes) / shell_tube_correction_factor_f32

=item shell_tube_max_p(r, shell_passes) / shell_tube_max_p_f32

=item correction_factor(arrangement, p, r) / correction_factor_f32

=item log_mean_temperature_difference(dt_a, dt_b) / log_mean_temperature_difference_f32

=item counterflow_lmtd(t_hot_in, t_hot_out, t_cold_in, t_cold_out) / counterflow_lmtd_f32

=item parallel_flow_lmtd(t_hot_in, t_hot_out, t_cold_in, t_cold_out) / parallel_flow_lmtd_f32

=item p_and_r(t_in, t_out, t_other_in, t_other_out) / p_and_r_f32

=item mean_temperature_difference(a, t_hot_in, t_hot_out, t_cold_in, t_cold_out) / mean_temperature_difference_f32

=item ua_from_temperatures(a, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty) / ua_from_temperatures_f32

=item shell_tube_effectiveness(ntu, cr, shell_passes) / shell_tube_effectiveness_f32

=item shell_tube_ntu(effectiveness, cr, shell_passes) / shell_tube_ntu_f32

=item series_counterflow_effectiveness(unit_effectiveness, cr, units) / series_counterflow_effectiveness_f32

=item series_counterflow_unit_effectiveness(effectiveness, cr, units) / series_counterflow_unit_effectiveness_f32

=item series_parallel_effectiveness(unit_effectiveness, cr, units) / series_parallel_effectiveness_f32

=item series_parallel_unit_effectiveness(effectiveness, cr, units) / series_parallel_unit_effectiveness_f32

=item counterflow_effectiveness(ntu, cr) / counterflow_effectiveness_f32

=item parallel_flow_effectiveness(ntu, cr) / parallel_flow_effectiveness_f32

=item phase_change_effectiveness(ntu) / phase_change_effectiveness_f32

=item counterflow_temperatures_at(t_hot_in, t_cold_in, c_hot, c_cold, ua, z) / counterflow_temperatures_at_f32

=item parallel_flow_temperatures_at(t_hot_in, t_cold_in, c_hot, c_cold, ua, z) / parallel_flow_temperatures_at_f32

=item effectiveness(arrangement, ntu, cr) / effectiveness_f32

=item rate(arrangement, t_hot_in, t_cold_in, c_hot, c_cold, ua) / rate_f32

=item ntu(arrangement, effectiveness, cr) / ntu_f32

=item size_ua(arrangement, t_hot_in, t_cold_in, c_hot, c_cold, duty) / size_ua_f32

=back

=head1 ERRORS

Each call owns its detail. Nonzero status throws a L<Math::RiceMath::HtHx::Error>
subclass with status, kind, field, reason and zero-based argument position.
C<LibraryNotFound> names C<RICEMATH_HT_HX_LIB> and the repository release path.

=head1 LICENSE

Copyright Kevin J. Rice. MIT OR Apache-2.0.

=cut
