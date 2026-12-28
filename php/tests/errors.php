<?php
declare(strict_types=1);

// Errors: the kind, the position and the fields of the C error detail.
require __DIR__ . '/bootstrap.php';

use RiceMath\Gum\ErrorKind;
use RiceMath\Gum\Gum;
use RiceMath\Gum\GumException;

try {
    Gum::combinedStandardUncertainty([1.0, 2.0], [1.0, -1.0]);
    fail('a negative uncertainty did not fail');
} catch (GumException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'kind of a negative uncertainty');
    check($e->field === 'u', 'field of a negative uncertainty: ' . $e->field);
    check($e->position === 2, 'position of a negative uncertainty (C argument u)');
    check($e->reason !== '', 'reason is empty');
}
try {
    Gum::combinedStandardUncertainty([1.0], [1.0, 2.0]);
    fail('lists of different lengths did not fail');
} catch (GumException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'kind of lists of different lengths');
    check($e->field === 'u' && $e->reason !== '', 'field and reason of a wrong length');
}
try {
    Gum::normalQuantile(2.0);
    fail('a probability above 1 did not fail');
} catch (GumException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'kind of a probability above 1');
}
try {
    Gum::normalQuantileF32(NAN);
    fail('NaN did not fail');
} catch (GumException $e) {
    check($e->getCode() === $e->kind->value, 'the code of the exception is the kind');
}
check(Gum::errorKind(1) === 1, 'errorKind');
check(Gum::errorKindName(1) !== '', 'errorKindName');
check(Gum::version() !== '', 'version');
check(abs(Gum::normalCdf(0.0) - 0.5) < 1e-15, 'normalCdf(0)');
echo "errors ok\n";
