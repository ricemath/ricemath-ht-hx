package main;

use 5.020;
use strict;
use warnings;
use autodie;
use English    qw(-no_match_vars);
use File::Find qw(find);
use File::Spec;
use FindBin qw($RealBin);
use Test2::V0;
use Math::RiceMath::HtHx ();

pass('module loads');

my $dist          = File::Spec->rel2abs( File::Spec->catdir( $RealBin, '..' ) );
my $manifest_path = File::Spec->catfile( $dist, 'MANIFEST' );
open my $manifest_file, '<', $manifest_path;
my @manifest = <$manifest_file>;
close $manifest_file;
chomp @manifest;

my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            push @files, File::Spec->abs2rel( $File::Find::name, $dist );
            return;
        },
    },
    $dist
);
is( [ sort @manifest ], [ sort @files ], 'MANIFEST lists every dist file exactly once' );
for my $file (@manifest) {
    ok( -f File::Spec->catfile( $dist, $file ), "MANIFEST entry exists: $file" );
}

my $cargo_path = File::Spec->catfile( $dist, '..', 'Cargo.toml' );
open my $cargo_file, '<', $cargo_path;
my $cargo = do { local $INPUT_RECORD_SEPARATOR = undef; <$cargo_file> };
close $cargo_file;
my ($version) = $cargo =~ /^version\s*=\s*"([^"]+)"/msx;
ok( defined $version, 'Cargo package has a version' );
is( $Math::RiceMath::HtHx::VERSION, $version, 'Perl version equals Cargo version' );

done_testing;

1;
