<?php
declare(strict_types=1);

// Loader: RICEMATH_GUM_LIB first, then php/lib/, then the system search.
require __DIR__ . '/bootstrap.php';

use RiceMath\Gum\ErrorKind;
use RiceMath\Gum\Gum;
use RiceMath\Gum\GumException;
use RiceMath\Gum\Native;

$good = getenv('RICEMATH_GUM_LIB');
check($good !== false && is_file($good), 'RICEMATH_GUM_LIB must name the built library');

Native::reset();
check(Gum::version() !== '', 'the library loads with RICEMATH_GUM_LIB');

// A wrong path in the variable: the loader goes on with php/lib/ and the system search.
putenv('RICEMATH_GUM_LIB=/nonexistent/libricemath_gum_capi.so');
Native::reset();
try {
    Gum::version();
    echo "loader: the system search found a library after the wrong path\n";
} catch (GumException $e) {
    check($e->kind === ErrorKind::Loader, 'kind of a loader error');
    foreach (['/nonexistent/libricemath_gum_capi.so', 'php/lib', 'system search'] as $text) {
        $text = str_replace('php/lib', '/lib/', $text);
        check(str_contains($e->getMessage(), $text), "the message does not name: $text");
    }
}

// A variable that is not set is named in the message when nothing is found.
putenv('RICEMATH_GUM_LIB');
Native::reset();
try {
    Gum::version();
} catch (GumException $e) {
    check(str_contains($e->getMessage(), 'RICEMATH_GUM_LIB (not set)'), 'unset variable is not named');
}
putenv('RICEMATH_GUM_LIB=' . $good);
Native::reset();
check(Gum::version() !== '', 'the library loads again');
echo "loader ok\n";
