package Math::RiceMath::Gum::Test::Dist;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find;
use File::Spec;
use FindBin qw($Bin);
use lib "$FindBin::Bin/../lib";

my $perl_dir = File::Spec->catdir( $Bin, File::Spec->updir );
my $root     = File::Spec->catdir( $perl_dir, File::Spec->updir );

my %in_manifest;
open my $mh, '<', File::Spec->catfile( $perl_dir, 'MANIFEST' ) or croak "MANIFEST: $!";
while ( my $line = <$mh> ) {
    chomp $line;
    next if $line eq q{};
    $in_manifest{ ( split /\s+/x, $line )[0] } = 1;
}
close $mh;

my %on_disk;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            $on_disk{ File::Spec->abs2rel( $File::Find::name, $perl_dir ) } = 1;
        },
    },
    $perl_dir
);

for my $f ( sort keys %on_disk ) {
    next if $f =~ m{^(?:blib/|pm_to_blib|Makefile$|MYMETA|Makefile\.old)}x;
    ok( $in_manifest{$f}, "$f is in MANIFEST" );
}
for my $f ( sort keys %in_manifest ) {
    ok( -e File::Spec->catfile( $perl_dir, $f ), "MANIFEST line $f exists" );
}

open my $ch, '<', File::Spec->catfile( $root, 'Cargo.toml' ) or croak "Cargo.toml: $!";
my $cargo;
while ( my $line = <$ch> ) {
    if ( $line =~ /^version\s*=\s*"([^"]+)"/x ) { $cargo = $1; last }
}
close $ch;

require Math::RiceMath::Gum;
is( $Math::RiceMath::Gum::VERSION, $cargo, 'VERSION equals Cargo.toml' );
ok( Math::RiceMath::Gum->can('import'), 'the module loads' );

done_testing;

1;
