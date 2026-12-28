<?php
declare(strict_types=1);

// Runs the example of php/README.md and compares its output with the output on the page.
require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents('php/README.md');
check((bool) preg_match('/```php\n(.*?)```\n\nOutput:\n\n```text\n(.*?)```/s', $page, $m), 'no example with output');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page says the package is in preparation');
$code = str_replace(
    "require __DIR__ . '/vendor/autoload.php';",
    "require '" . __DIR__ . "/bootstrap.php';",
    $m[1],
);
check($code !== $m[1], 'the example has no line with the autoloader of Composer');
$file = 'target/php/page_example.php';
check(is_dir('target/php') || mkdir('target/php', 0777, true), 'cannot make target/php');
file_put_contents($file, $code);
$command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 ' . escapeshellarg($file) . ' 2>&1';
$output = (string) shell_exec($command);
check($output === $m[2], "example output differs.\nwant:\n{$m[2]}\ngot:\n$output");
echo "page ok\n";
