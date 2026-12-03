package Math::RiceMath::HtHx;

use 5.020;
use strict;
use warnings;
use Exporter qw(import);

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::HtHx - Heat exchanger calculations through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::HtHx ();

=head1 DESCRIPTION

This distribution provides the foundation for a Perl binding to the RiceMath
heat exchanger C library using FFI::Platypus 2.x. No calculation functions are
exported yet. The C library is built separately from the C<ricemath-ht-hx-capi>
workspace member.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
