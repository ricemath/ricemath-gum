<?php
declare(strict_types=1);

// Errors: the kind, the position and the fields of the C error detail.
require __DIR__ . '/bootstrap.php';

use RiceMath\Gum\Distribution;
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
// A call with a list result, an optional limit, a callback and a distribution list.
$limits = Gum::acceptanceLimits(0.0, 10.0, 0.5, 0.95);
check(count($limits) === 2 && $limits[0] > 0.0 && $limits[1] < 10.0, 'acceptanceLimits');
$decision = Gum::conformityDecision(5.0, 0.5, null, 10.0, 0, 0.0);
check($decision['decision'] === 0, 'conformityDecision accepts a value inside the limit');
$x = [0.0, 0.0];
$values = array_fill(0, 2000, 0.0);
$summary = Gum::monteCarloFixed(
    static fn (array $v): float => $v[0] + $v[1],
    [Distribution::normal(1.0, 0.1), Distribution::normal(2.0, 0.1)],
    static fn (): int => random_int(PHP_INT_MIN, PHP_INT_MAX),
    0.95,
    $x,
    $values,
);
check(abs($summary->mean - 3.0) < 0.05, 'monteCarloFixed mean');
check($summary->standardUncertainty > 0.1 && $summary->standardUncertainty < 0.2, 'monteCarloFixed u');
echo "errors ok\n";
