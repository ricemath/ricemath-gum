use strict;
use warnings;
use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Math::RiceMath::Gum',
    VERSION_FROM     => 'lib/Math/RiceMath/Gum.pm',
    ABSTRACT_FROM    => 'lib/Math/RiceMath/Gum.pm',
    MIN_PERL_VERSION => '5.020',
    PREREQ_PM        => {},
    TEST_REQUIRES    => { 'Test2::V0' => 0 },
    LICENSE          => 'mit',
    META_MERGE       => { license => [qw(mit apache_2_0)] },
);
