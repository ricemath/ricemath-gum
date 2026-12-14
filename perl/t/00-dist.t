package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find;
use File::Spec;
use FindBin qw($Bin);
use lib "$FindBin::Bin/../lib";
use version ();

my $perl_dir = File::Spec->catdir( $Bin,      File::Spec->updir );
my $root     = File::Spec->catdir( $perl_dir, File::Spec->updir );

sub slurp {
    my ($path) = @_;
    open my $fh, '<:raw', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "$path: $!";
    return $text;
}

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
    next if $f =~ m{^blib/}x || $f =~ /^(?:pm_to_blib|Makefile|Makefile[.]old|MANIFEST[.]bak)$/x;
    next if $f =~ /^(?:MYMETA|META)[.]/x;
    ok( $in_manifest{$f}, "$f is in MANIFEST" );
}
for my $f ( sort keys %in_manifest ) {
    ok( -e File::Spec->catfile( $perl_dir, $f ), "MANIFEST line $f exists" );
}

require Math::RiceMath::Gum;
ok( version::is_strict($Math::RiceMath::Gum::VERSION), 'VERSION is a strict CPAN version' );
ok( Math::RiceMath::Gum->can('import'),                'the module loads' );

my $cargo_file = File::Spec->catfile( $root, 'Cargo.toml' );
if ( -f $cargo_file ) {
    open my $ch, '<', $cargo_file or croak "Cargo.toml: $!";
    my $cargo;
    while ( my $line = <$ch> ) {
        if ( $line =~ /^version\s*=\s*"([^"]+)"/x ) { $cargo = $1; last }
    }
    close $ch;
    ( my $have = $Math::RiceMath::Gum::VERSION ) =~ s/^v//x;
    is( $have, $cargo, 'VERSION equals Cargo.toml' );
}

my $bundled = File::Spec->catdir( $Bin, 'fixtures' );
my @sources = grep { -d $_ } map { File::Spec->catdir( $root, 'tests', $_ ) } qw(fixtures data);
if (@sources) {
    opendir my $dh, $bundled or croak "fixtures: $!";
    for my $name ( sort grep { !/^[.]/x } readdir $dh ) {
        my ($from) = grep { -f $_ } map { File::Spec->catfile( $_, $name ) } @sources;
        ok( defined $from, "fixture $name has a source in the repository" ) or next;
        is( slurp( File::Spec->catfile( $bundled, $name ) ),
            slurp($from), "fixture $name is byte-equal to its source" );
    }
    closedir $dh;
}

my $cpan_wf = File::Spec->catfile( $root, '.github', 'workflows', 'cpan.yml' );
if ( -e File::Spec->catfile( $root, '.git' ) ) {
    ok( -f $cpan_wf, 'the CPAN workflow .github/workflows/cpan.yml exists' );
    my $wf = -f $cpan_wf ? slurp($cpan_wf) : q{};
    like( $wf, qr{tags:\s*\[\s*'v[*]',\s*'perl-v[*]'\s*\]}x, 'the CPAN workflow triggers on v* and perl-v* tags' );
    like( $wf, qr{^\s*workflow_dispatch:}mx, 'the CPAN workflow has a manual workflow_dispatch trigger' );
    like( $wf, qr{^\s+environment:\s*cpan\s*$}mx, 'the CPAN publish job uses environment cpan' );
    like(
        $wf,
        qr{if:\s*github[.]event_name\s*==\s*'push'\s*&&\s*\(startsWith\(github[.]ref,\s*'refs/tags/v'\)\s*[|][|]\s*startsWith\(github[.]ref,\s*'refs/tags/perl-v'\)\)}x,
        'the CPAN publish job runs only for a pushed tag'
    );
    like( $wf, qr{fastapi[.]metacpan[.]org/v1/release/}x, 'the CPAN publish job checks MetaCPAN for a duplicate release' );
    my ($upload_line) = grep {/cpan-upload/x} split /\n/x, $wf;
    ok( defined $upload_line && $upload_line =~ /PAUSE_USER/x,
        'cpan-upload uses the PAUSE secrets' );
}
else {
    pass('not a clone: the CPAN workflow check is skipped');
}

done_testing;

1;
