<?php
declare(strict_types=1);

namespace RiceMath\Gum;

/** The kind of an error of the C library, or Loader when the library was not found. */
enum ErrorKind: int
{
    case Ok = 0;
    case InvalidInput = 1;
    case NoValue = 2;
    case NoConvergence = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    case Loader = 100;
}
