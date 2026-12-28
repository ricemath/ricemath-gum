<?php
declare(strict_types=1);

// Replays the rows of tests/fixtures/values.tsv and values_f32.tsv for the functions that the
// Java replay test covers, with the same bounds. Run from the root of the repository.
require __DIR__ . '/bootstrap.php';

use RiceMath\Gum\ErrorKind;
use RiceMath\Gum\Gum;
use RiceMath\Gum\GumException;

function num(string $s): float
{
    return match (strtolower($s)) {
        'nan' => NAN,
        'inf', '+inf' => INF,
        '-inf' => -INF,
        default => (float) $s,
    };
}

/** @return list<float> */
function numbers(string $s): array
{
    return ($s === '-' || $s === '') ? [] : array_map('num', explode(',', $s));
}

/** Parse an unsigned 64-bit decimal text into the bits of a PHP int. */
function unsigned(string $text): int
{
    $hi = 0;
    $lo = 0;
    foreach (str_split($text) as $digit) {
        $lo = $lo * 10 + (int) $digit;
        $carry = $lo >> 32;
        $lo &= 0xffffffff;
        $hi = ($hi * 10 + $carry) & 0xffffffff;
    }
    return ($hi << 32) | $lo;
}

/** Return the calls: each takes the variant, n, the numbers and the precision. */
function calls(): array
{
    $c = [];
    $one = ['normal_cdf' => 'normalCdf', 'normal_quantile' => 'normalQuantile',
        'type_b_degrees_of_freedom' => 'typeBDegreesOfFreedom'];
    $two = ['student_t_cdf' => 'studentTCdf', 'student_t_quantile' => 'studentTQuantile',
        'coverage_factor' => 'coverageFactor', 'coverage_probability' => 'coverageProbability'];
    $lists = ['combined_standard_uncertainty' => 'combinedStandardUncertainty',
        'combined_standard_uncertainty_covariance' => 'combinedStandardUncertaintyCovariance'];
    foreach (array_merge($one, $two, ['expanded_uncertainty' => 'expandedUncertainty']) as $fn => $m) {
        $c[$fn] = static fn (string $v, int $n, array $a, bool $s): float
            => Gum::{$s ? $m . 'F32' : $m}(...array_slice($a, 0, $fn === 'expanded_uncertainty' ? 3
                : (isset($one[$fn]) ? 1 : 2)));
    }
    $c['uniform_open'] = static function (string $v, int $n, array $a, bool $s): float {
        $bits = unsigned(substr($v, 1));
        return $s ? Gum::uniformOpenF32($bits) : Gum::uniformOpen($bits);
    };
    foreach ($lists as $fn => $m) {
        $c[$fn] = static fn (string $v, int $n, array $a, bool $s): float
            => Gum::{$s ? $m . 'F32' : $m}(array_slice($a, 0, $n), array_slice($a, $n));
    }
    $c['combined_standard_uncertainty_correlated'] = static function (string $v, int $n, array $a, bool $s): float {
        $e = min(2 * $n, count($a));
        $f = $s ? 'combinedStandardUncertaintyCorrelatedF32' : 'combinedStandardUncertaintyCorrelated';
        return Gum::$f(array_slice($a, 0, $n), array_slice($a, $n, $e - $n), array_slice($a, $e));
    };
    $c['effective_degrees_of_freedom'] = static function (string $v, int $n, array $a, bool $s): float {
        $e = min(2 * $n, count($a));
        $f = $s ? 'effectiveDegreesOfFreedomF32' : 'effectiveDegreesOfFreedom';
        return Gum::$f(array_slice($a, 0, $n), array_slice($a, $n, $e - $n), array_slice($a, $e));
    };
    return $c;
}

function errorOf(string $want, GumException $e): ?string
{
    if (str_starts_with($want, 'InvalidInput:')) {
        $field = substr($want, strlen('InvalidInput:'));
        return ($e->kind === ErrorKind::InvalidInput && $e->field === $field)
            ? null : "expected $want, got {$e->kind->name} {$e->field}";
    }
    $kind = $want === 'NoValue' ? ErrorKind::NoValue : ErrorKind::NoConvergence;
    return $e->kind === $kind ? null : "expected $want, got {$e->kind->name}";
}

function replay(string $file, bool $single, array $calls, array &$failures): int
{
    $eps = $single ? 2.0 ** -23 : 2.0 ** -52;
    $col = [];
    $rows = 0;
    $seen = [];
    foreach (file($file, FILE_IGNORE_NEW_LINES) as $line) {
        if ($line === '' || $line[0] === '#') {
            continue;
        }
        $f = explode("\t", $line);
        if ($col === []) {
            $col = array_flip($f);
            continue;
        }
        $name = $f[$col['function']];
        if (!isset($calls[$name])) {
            continue;
        }
        $rows++;
        $seen[$name] = true;
        $id = basename($file) . " {$f[0]} {$f[1]} args={$f[$col['args']]}";
        $n = $f[$col['n']];
        $want = $f[$col['error']];
        $y = NAN;
        $error = null;
        try {
            $y = $calls[$name]($f[$col['variant']], $n === '-' ? 0 : (int) $n, numbers($f[$col['args']]), $single);
        } catch (GumException $e) {
            $error = $want === '-' ? 'unexpected ' . $e->getMessage() : errorOf($want, $e);
            if ($error === null) {
                continue;
            }
        }
        if ($error === null && $want !== '-') {
            $error = "expected $want, got $y";
        }
        if ($error !== null) {
            $failures[] = "$id: $error";
            continue;
        }
        $o = num($f[$col['o']]);
        if (is_infinite($o)) {
            if ($y !== $o) {
                $failures[] = "$id: infinite oracle $o, got $y";
            }
            continue;
        }
        $unit = num($f[$col['scale']]) * ($f[$col['unit']] === 'eps' ? $eps : 1.0);
        $bound = num($f[$col['k']]) * $unit;
        $exact = $bound <= 0 && pack('d', $y) === pack('d', $o);
        if (!$exact && !(abs($y - $o) <= $bound)) {
            $failures[] = "$id: got $y oracle $o bound $bound";
        }
        $xs = $f[$col['x']];
        if ($xs !== '-') {
            $x = num($xs);
            if (!(abs($y - $x) <= $bound + abs($x - $o))) {
                $failures[] = "$id: route X got $y x $x";
            }
        }
    }
    foreach (array_keys($calls) as $name) {
        if (!isset($seen[$name])) {
            $failures[] = basename($file) . ": no rows of $name";
        }
    }
    return $rows;
}

$failures = [];
$calls = calls();
$a = replay('tests/fixtures/values.tsv', false, $calls, $failures);
$b = replay('tests/fixtures/values_f32.tsv', true, $calls, $failures);
// A function of the headers with no replay call is named here; it is not a failure.
preg_match_all('/\b(rm_gum_\w+)\(/', (string) file_get_contents('capi/include/ricemath_gum.h'), $m);
$without = [];
foreach (array_unique($m[1]) as $c) {
    $base = preg_replace('/_f32$/', '', substr($c, 7));
    if (!isset($calls[$base])) {
        $without[$base] = true;
    }
}
echo 'no replay data for ' . count($without) . ' function(s): the Java replay covers only the'
    . ' functions that take numbers and lists; the others are checked by the coverage test and'
    . " the other tests: " . implode(', ', array_keys($without)) . "\n";
if ($failures !== []) {
    fwrite(STDERR, implode("\n", array_slice($failures, 0, 40)) . "\n" . count($failures) . " rows failed\n");
    exit(1);
}
echo "replay ok: $a f64 rows, $b f32 rows\n";
