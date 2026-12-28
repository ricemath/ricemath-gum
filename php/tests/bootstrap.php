<?php
declare(strict_types=1);

// Autoloader for the tests: the classes of php/src/ with the namespace RiceMath\Gum.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $message, string $file, int $line): bool {
    throw new \ErrorException($message, 0, $no, $file, $line);
});
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Gum\\';
    if (str_starts_with($class, $prefix)) {
        require __DIR__ . '/../src/' . substr($class, strlen($prefix)) . '.php';
    }
});

/** Fail the test: print the text and stop with exit code 1. */
function fail(string $text): never
{
    fwrite(STDERR, "FAIL: $text\n");
    exit(1);
}

/** Check a condition. */
function check(bool $ok, string $text): void
{
    if (!$ok) {
        fail($text);
    }
}
