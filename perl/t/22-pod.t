#!/usr/bin/env perl
use strict;
use warnings;
use Test2::V0;
use File::Find ();
use File::Spec ();
use FindBin    qw($Bin);
use Pod::Checker ();

my $root = File::Spec->catdir( $Bin, File::Spec->updir );
my $lib  = File::Spec->catdir( $root, 'lib' );
my $main = File::Spec->catfile( $lib, qw(Math RiceMath Gum.pm) );

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or die "cannot read $path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or die "cannot close $path: $!";
    return $text;
}

# Pod::Checker on every module.
my @modules;
File::Find::find( { wanted => sub { push @modules, $File::Find::name if /\.pm\z/ }, no_chdir => 1 }, $lib );
@modules = sort @modules;
ok( scalar @modules, 'found modules under lib/' );
for my $file (@modules) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    open my $null, '>', File::Spec->devnull or die;
    $checker->parse_from_file( $file, $null );
    close $null or die;
    is( [ $checker->num_errors, $checker->num_warnings ], [ 0, 0 ], "Pod::Checker clean: $file" );
}

# Required sections in order.
my $text     = slurp($main);
my @required = (
    'NAME',     'VERSION',                  'SYNOPSIS', 'DESCRIPTION', 'INSTALLATION', 'EXPORTS', 'FUNCTIONS',
    'ERRORS',   'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',     'AUTHOR',       'COPYRIGHT AND LICENSE',
);
my @found = $text =~ /^=head1 (.+?)\s*$/mg;
is( \@found, \@required, 'Gum.pm has the 13 =head1 sections in order' );
like( $text, qr{https://justanyone\.com}, 'Gum.pm names https://justanyone.com' );

# Coverage of @EXPORT_OK.
require lib;
lib->import($lib);
require Math::RiceMath::Gum;
my @exports = @Math::RiceMath::Gum::EXPORT_OK;
ok( scalar @exports, 'EXPORT_OK is not empty' );
my ($functions) = $text =~ /^=head1 FUNCTIONS\n(.*?)^=head1 /ms;
for my $name (@exports) {
    my ($body) = $functions =~ /^=head2 \Q$name\E\s*\n(.*?)(?=^=head2 |\z)/ms;
    ok( defined $body && $body =~ /\w{3}/, "documented: $name" );
}

# SYNOPSIS runs.
my ($syn) = $text =~ /^=head1 SYNOPSIS\n(.*?)^=head1 /ms;
my $code = join "\n", grep { /^(?:    |\t)/ } split /\n/, $syn;
$code =~ s/^(?:    |\t)//mg;
ok( length $code, 'SYNOPSIS has a code block' );
unlike( $code, qr/^\s*print\s+\$(?:Math::RiceMath::Gum::)?VERSION\s*;?\s*$/m, 'SYNOPSIS is not only $VERSION' );
my $dir    = File::Spec->tmpdir;
my $script = File::Spec->catfile( $dir, "gum-synopsis-$$.pl" );
open my $out, '>', $script or die "cannot write $script: $!";
print {$out} $code, "\n";
close $out or die;
my $output = qx{"$^X" "-I$lib" "$script" 2>&1};
my $status = $?;
unlink $script;
is( $status, 0, 'SYNOPSIS exits 0' );
ok( length $output && $output =~ /\S/, 'SYNOPSIS prints output' );

# Changes mentions the version.
my $version = $Math::RiceMath::Gum::VERSION;
$version =~ s/\Av//;
my $changes = File::Spec->catfile( $root, 'Changes' );
ok( -f $changes, 'Changes exists' );
like( slurp($changes), qr/\bv?\Q$version\E\b/, 'Changes mentions the version' );

done_testing;
