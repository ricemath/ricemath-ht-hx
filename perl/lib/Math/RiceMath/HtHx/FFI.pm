package Math::RiceMath::HtHx::FFI;
use 5.020;
use strict;
use warnings;
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use Math::RiceMath::HtHx::Error;

my $root = dirname(
    dirname( dirname( dirname( dirname( dirname( File::Spec->rel2abs(__FILE__) ) ) ) ) ) );

sub load {
    my $suffix   = $^O eq 'darwin' ? 'dylib' : 'so';
    my $default  = File::Spec->rel2abs("$root/target/release/libricemath_ht_hx_capi.$suffix");
    my $override = $ENV{RICEMATH_HT_HX_LIB};
    my $path     = defined $override ? $override : $default;
    if ( !-f $path ) {
        Math::RiceMath::HtHx::Error::LibraryNotFound->throw(
            {         message => 'Library not found: RICEMATH_HT_HX_LIB='
                    . ( defined $override ? $override : '(unset)' )
                    . "; repository library=$default",
            }
        );
    }
    my $ffi = FFI::Platypus->new( api => 2 );
    $ffi->lib($path);
    return $ffi;
}

package Math::RiceMath::HtHx::FFI::Detail;    ## no critic (Modules::ProhibitMultiplePackages) -- Keep ABI records private to the loader.
use FFI::Platypus::Record;
record_layout_1(
    qw(sint32 code uint32 set uint64 expected uint64 found uint64 index
        double expected_value double found_value string(32) field string(128) reason)
);

package Math::RiceMath::HtHx::FFI::Rating;    ## no critic (Modules::ProhibitMultiplePackages) -- Keep ABI records private to the loader.
use FFI::Platypus::Record;
record_layout_1(qw(double duty double t_hot_out double t_cold_out));

package Math::RiceMath::HtHx::FFI::Rating32;    ## no critic (Modules::ProhibitMultiplePackages) -- Keep ABI records private to the loader.
use FFI::Platypus::Record;
record_layout_1(qw(float duty float t_hot_out float t_cold_out));

package Math::RiceMath::HtHx::FFI::Peak;        ## no critic (Modules::ProhibitMultiplePackages) -- Keep ABI records private to the loader.
use FFI::Platypus::Record;
record_layout_1(qw(double ntu double effectiveness));

package Math::RiceMath::HtHx::FFI::Peak32;      ## no critic (Modules::ProhibitMultiplePackages) -- Keep ABI records private to the loader.
use FFI::Platypus::Record;
record_layout_1(qw(float ntu float effectiveness));
1;
__END__
=head1 NAME

Math::RiceMath::HtHx::FFI - Internal C loader and caller-owned records

=head1 DESCRIPTION

Loads the library selected by C<RICEMATH_HT_HX_LIB>, or the repository release
library. Records follow the C header field order and widths.

=cut
