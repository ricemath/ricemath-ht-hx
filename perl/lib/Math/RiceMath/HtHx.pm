package Math::RiceMath::HtHx;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Carp     qw(croak);
use Math::RiceMath::HtHx::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;
my $ffi;
my @functions = (
    [   'crossflow_cmax_mixed_effectiveness', 'rm_hx_crossflow_cmax_mixed_effectiveness',
        qw(ntu cr)
    ],
    [   'crossflow_cmin_mixed_effectiveness', 'rm_hx_crossflow_cmin_mixed_effectiveness',
        qw(ntu cr)
    ],
    [   'crossflow_both_mixed_effectiveness', 'rm_hx_crossflow_both_mixed_effectiveness',
        qw(ntu cr)
    ],
    [ 'crossflow_cmax_mixed_ntu',        'rm_hx_crossflow_cmax_mixed_ntu',  qw(effectiveness cr) ],
    [ 'crossflow_cmin_mixed_ntu',        'rm_hx_crossflow_cmin_mixed_ntu',  qw(effectiveness cr) ],
    [ 'crossflow_both_mixed_peak',       'rm_hx_crossflow_both_mixed_peak', qw(cr) ],
    [ 'crossflow_both_mixed_ntu',        'rm_hx_crossflow_both_mixed_ntu',  qw(effectiveness cr) ],
    [ 'crossflow_unmixed_effectiveness', 'rm_hx_crossflow_unmixed_effectiveness', qw(ntu cr) ],
    [   'crossflow_unmixed_effectiveness_approx', 'rm_hx_crossflow_unmixed_effectiveness_approx',
        qw(ntu cr)
    ],
    [ 'crossflow_unmixed_ntu',        'rm_hx_crossflow_unmixed_ntu',        qw(effectiveness cr) ],
    [ 'counterflow_ntu',              'rm_hx_counterflow_ntu',              qw(effectiveness cr) ],
    [ 'parallel_flow_ntu',            'rm_hx_parallel_flow_ntu',            qw(effectiveness cr) ],
    [ 'phase_change_ntu',             'rm_hx_phase_change_ntu',             qw(effectiveness) ],
    [ 'shell_tube_correction_factor', 'rm_hx_shell_tube_correction_factor', qw(p r shell_passes) ],
    [ 'shell_tube_max_p',             'rm_hx_shell_tube_max_p',             qw(r shell_passes) ],
    [ 'correction_factor',            'rm_hx_correction_factor',            qw(arrangement p r) ],
);

for my $row (@functions) {
    my ( $name, $c_name, @args ) = @{$row};
    for my $narrow ( 0, 1 ) {
        my $public       = $name . ( $narrow ? '_f32' : q{} );
        my $scalar       = $narrow ? 'float' : 'double';
        my $result_class = 'Math::RiceMath::HtHx::FFI::Peak' . ( $narrow ? '32' : q{} );
        my $peak         = $name eq 'crossflow_both_mixed_peak';
        my @types
            = map { $_ eq 'shell_passes' ? 'uint32' : $_ eq 'arrangement' ? 'sint32' : $scalar }
            @args;
        splice @types, 1, 0, 'uint32' if $name eq 'correction_factor';
        my $function;
        my $wrapper = sub {
            my @values = @_;
            if ( @values != @args ) { croak "$public expects " . scalar(@args) . " arguments\n"; }

            # An arrangement is a C code, or [code, shell_passes] for shell-and-tube.
            if ( $name eq 'correction_factor' ) {
                my $arrangement = shift @values;
                unshift @values,
                    ref $arrangement eq 'ARRAY' ? @{$arrangement} : ( $arrangement, 0 );
            }
            $ffi      //= Math::RiceMath::HtHx::FFI::load();
            $function //= $ffi->function(
                $c_name . ( $narrow ? '_f32' : q{} ),
                [   @types,
                    $peak ? "record($result_class)*" : "$scalar*",
                    'record(Math::RiceMath::HtHx::FFI::Detail)*'
                ],
                'sint32'
            );
            my $detail = Math::RiceMath::HtHx::FFI::Detail->new;
            my $out    = $peak ? $result_class->new : 0;
            my $status = $function->call( @values, $peak ? $out : \$out, $detail );
            if ($status) { Math::RiceMath::HtHx::Error->from_detail($detail)->throw; }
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

Functions are optional exports, use dimensionless inputs, and return a scalar
except the peak, which returns a hash with C<ntu> and C<effectiveness>.
Each C<_f32> twin rounds inputs and calculates in single precision.
C<cr> is Cmin/Cmax in [0,1]; NTU is nonnegative; effectiveness is in [0,1].
Inverse functions require effectiveness below the arrangement's finite limit.

=head1 FUNCTIONS

=head2 crossflow_cmax_mixed_effectiveness(ntu, cr) / crossflow_cmax_mixed_effectiveness_f32

Returns effectiveness from NTU and capacity ratio.

=head2 crossflow_cmin_mixed_effectiveness(ntu, cr) / crossflow_cmin_mixed_effectiveness_f32

Returns effectiveness from NTU and capacity ratio.

=head2 crossflow_both_mixed_effectiveness(ntu, cr) / crossflow_both_mixed_effectiveness_f32

Returns effectiveness from NTU and capacity ratio.

=head2 crossflow_cmax_mixed_ntu(effectiveness, cr) / crossflow_cmax_mixed_ntu_f32

Returns NTU from effectiveness; the both-mixed inverse selects the rising branch.

=head2 crossflow_cmin_mixed_ntu(effectiveness, cr) / crossflow_cmin_mixed_ntu_f32

Returns NTU from effectiveness; the both-mixed inverse selects the rising branch.

=head2 crossflow_both_mixed_peak(cr) / crossflow_both_mixed_peak_f32

Returns the peak NTU and effectiveness for a positive capacity ratio.

=head2 crossflow_both_mixed_ntu(effectiveness, cr) / crossflow_both_mixed_ntu_f32

Returns NTU from effectiveness; the both-mixed inverse selects the rising branch.

=head2 crossflow_unmixed_effectiveness(ntu, cr) / crossflow_unmixed_effectiveness_f32

Returns effectiveness from NTU and capacity ratio.

=head2 crossflow_unmixed_effectiveness_approx(ntu, cr) / crossflow_unmixed_effectiveness_approx_f32

Returns effectiveness from NTU and capacity ratio.

=head2 crossflow_unmixed_ntu(effectiveness, cr) / crossflow_unmixed_ntu_f32

Returns NTU from effectiveness; the both-mixed inverse selects the rising branch.

=head2 counterflow_ntu(effectiveness, cr) / counterflow_ntu_f32

Returns NTU from effectiveness; the both-mixed inverse selects the rising branch.

=head2 parallel_flow_ntu(effectiveness, cr) / parallel_flow_ntu_f32

Returns NTU from effectiveness; the both-mixed inverse selects the rising branch.

=head2 phase_change_ntu(effectiveness) / phase_change_ntu_f32

Returns NTU from effectiveness; the both-mixed inverse selects the rising branch.

=head2 shell_tube_correction_factor(p, r, shell_passes) / shell_tube_correction_factor_f32

Returns the LMTD correction factor for P, R and a positive shell count.

=head2 shell_tube_max_p(r, shell_passes) / shell_tube_max_p_f32

Returns the largest P for a nonnegative R and a positive shell count.

=head2 correction_factor(arrangement, p, r) / correction_factor_f32

Arrangement is a C code (0 to 6), or C<[2, shell_passes]> for shell-and-tube.
Both-mixed correction is unsupported. Returns the LMTD correction factor.

=head1 ERRORS

Nonzero C status throws a L<Math::RiceMath::HtHx::Error> subclass with the
status, kind, field, reason and zero-based argument position from that call.
Missing libraries throw C<Math::RiceMath::HtHx::Error::LibraryNotFound>, naming
C<RICEMATH_HT_HX_LIB> and the repository release path. Set the environment
variable to select a library explicitly. Each call owns its error detail.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
