<?php
declare(strict_types=1);

namespace RiceMath\Gum;

use FFI\CData;

/** The one exception of the package: the kind and the fields of the C error detail. */
final class GumException extends \RuntimeException
{
    public function __construct(
        string $message,
        public readonly ErrorKind $kind,
        public readonly ?int $position = null,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        parent::__construct($message, $kind->value);
    }

    /** Make the exception of a failed call from its status and its error detail. */
    public static function fromDetail(int $status, CData $detail): self
    {
        $kind = ErrorKind::tryFrom($status & 255) ?? ErrorKind::UnknownError;
        $slot = $status >> 8;
        $set = $detail[0]->set;
        $field = \FFI::string($detail[0]->field);
        $reason = \FFI::string($detail[0]->reason);
        $text = $kind->name . ($field !== '' ? " ($field)" : '') . ($reason !== '' ? ": $reason" : '');
        return new self(
            $text,
            $kind,
            $slot > 0 ? $slot - 1 : null,
            $field,
            $reason,
            ($set & 1) !== 0 ? (int) $detail[0]->expected : null,
            ($set & 2) !== 0 ? (int) $detail[0]->found : null,
            ($set & 4) !== 0 ? (int) $detail[0]->index : null,
            ($set & 8) !== 0 ? (float) $detail[0]->expected_value : null,
            ($set & 16) !== 0 ? (float) $detail[0]->found_value : null,
        );
    }

    /** Make the exception of a library that was not found. */
    public static function notFound(array $tried): self
    {
        return new self('the C library was not found; tried: ' . implode('; ', $tried), ErrorKind::Loader);
    }
}
