<?php
declare(strict_types=1);

// Each function of the C headers needs a call in the wrapper or a line in php/not-in-this-package.tsv.
require __DIR__ . '/bootstrap.php';

$names = [];
foreach (glob('capi/include/*.h') ?: [] as $header) {
    preg_match_all('/^[^\/#\s][^(]*?\b(rm_gum_\w+)\(/m', (string) file_get_contents($header), $m);
    $names = array_merge($names, $m[1]);
}
$names = array_values(array_unique($names));
check($names !== [], 'no function name found in capi/include/*.h');

$wrapper = '';
foreach (glob('php/src/*.php') ?: [] as $file) {
    $wrapper .= file_get_contents($file);
}
$left = [];
foreach (file('php/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    [$name, $reason] = array_pad(explode("\t", $line, 2), 2, '');
    check(trim($reason) !== '', "no reason for $name in php/not-in-this-package.tsv");
    $left[$name] = $reason;
}
$page = (string) file_get_contents('php/README.md');
$missing = [];
foreach ($names as $name) {
    $inWrapper = str_contains($wrapper, "->$name(");
    if (!$inWrapper && !isset($left[$name])) {
        $missing[] = $name;
    }
    if ($inWrapper && isset($left[$name])) {
        $missing[] = "$name (in the wrapper and in the list of left out functions)";
    }
}
if ($missing !== []) {
    fail('function without a PHP call and without a line in php/not-in-this-package.tsv: '
        . implode(', ', $missing));
}
foreach (array_keys($left) as $name) {
    check(in_array($name, $names, true), "$name in php/not-in-this-package.tsv is not in the headers");
}
// Each wrapped function shows on the page with its method name.
foreach ($names as $name) {
    if (isset($left[$name])) {
        continue;
    }
    $base = preg_replace('/_f32$/', '', substr($name, 7));
    $parts = explode('_', (string) $base);
    $method = $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
    if (!in_array($base, ['version', 'error_kind', 'error_kind_name'], true)) {
        check(str_contains($page, "`$method`"), "function $name has no line on php/README.md");
    }
}
echo 'coverage ok: ' . count($names) . ' header function(s), ' . count($left) . " left out\n";
