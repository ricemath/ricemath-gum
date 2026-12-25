# pyrmathgum: notes for Python users

## Number types

The standard functions take Python floats and integers.
They calculate in double precision (f64) and return a Python `float`.
The functions with the suffix `_f32` change the numbers to single precision (f32).
They calculate in f32 and return the result as a Python `float`.

```python
import pyrmathgum as g

print(g.normal_cdf(0.0))
print(g.normal_cdf(0))
print(g.normal_cdf_f32(0.5))
```

## Sequences and buffers

An argument that is a sequence accepts a list, a tuple or an `array.array`.
The compiled module also accepts a `memoryview`.
The functions copy their inputs, so you can change them after the call.

```python
import array
import pyrmathgum as g

c = array.array("d", [1.0, 2.0])
print(g.combined_standard_uncertainty(c, (0.3, 0.2)))
```

## Output arguments

Some functions write results into an argument.
Give a new mutable `list` for each such argument.
The function replaces the content of the list.
`uncertainty_contributions` writes its `out` argument and returns a number.
`mc_summary` sorts its `values` argument in place.

```python
import pyrmathgum as g

out = [0.0, 0.0]
total = g.uncertainty_contributions([1.0, 2.0], [0.3, 0.2], out)
print(total, out)
```

## NaN and infinity

A NaN input is not permitted.
The function raises `InvalidInputError`.
Some arguments accept positive infinity.
For example, the degrees of freedom `nu` of `coverage_factor` can be infinite.

```python
import math
import pyrmathgum as g

try:
    g.normal_cdf(math.nan)
except g.InvalidInputError as error:
    print(error)
print(g.coverage_factor(0.95, math.inf))
```

## Errors

A failed call raises an exception.
It does not return a status.
All classes come from `GumError`.

| Class | Also a | C status kind |
|---|---|---|
| `InvalidInputError` | `ValueError` | 1, `invalid_input` |
| `NoValueError` | `ArithmeticError` | 2, `no_value` |
| `NoConvergenceError` | `ArithmeticError` | 3, `no_convergence` |
| `NullPointerError` | `ValueError` | 4, `null_pointer` |
| `PanicError` | `ArithmeticError` | 5, `panic` |
| `UnknownError` | `ArithmeticError` | 6 and other kinds |

`LibraryNotFoundError` is an `OSError`.
It is raised at import when no C library file exists.
An invalid input in the Rust core becomes `InvalidInputError`.
A `NoValue` error of the core becomes `NoValueError`.
A `NoConvergence` error of the core becomes `NoConvergenceError`.

Each `GumError` has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
The low byte of `status` is the kind.
The upper part is the position of the argument in the C call, plus one.
The fields `expected`, `found`, `index`, `expected_value` and `found_value` are `None` when they are not set.

```python
import pyrmathgum as g

try:
    g.combined_standard_uncertainty([1.0], [1.0, 2.0])
except g.GumError as error:
    print(error.status, error.kind_name, error.name, error.position)
```

## Keyword arguments and defaults

Each function takes its arguments by position or by keyword.
The names are in the stub file `__init__.pyi`.
The functions have no default values.
The dataclass `Distribution` has the defaults `a=0.0`, `b=0.0` and `c=0.0`.

```python
import pyrmathgum as g

print(g.coverage_factor(p=0.95, nu=10.0))
```

## Callbacks

A model for Monte Carlo, for derivatives or for a budget is a Python function.
So is a random source.
The ctypes layer calls these functions.
The compiled module has none of these functions.
A callback that raises `ArithmeticError`, `LookupError`, `TypeError`, `ValueError` or `AttributeError` stops the call.
The wrapper raises that exception after the native call returns.

```python
import pyrmathgum as g

def model(x):
    raise ValueError("bad model")

inputs = [g.Distribution(g.DistributionKind.NORMAL, 10.0, 0.2)]
try:
    g.monte_carlo_fixed(model, inputs, lambda: 1, 0.95, [0.0], [0.0] * 10)
except ValueError as error:
    print(error)
```

## Threads and the GIL

The C library has no stored state.
The compiled module releases the GIL during the core call.
`ctypes` releases the GIL during a native call.
A Python callback takes the GIL again.
Give each thread its own writable lists and its own random state.
The test `python/tests/test_threads.py` compares concurrent calls with serial calls.

## Compiled module or ctypes layer

Two layers can serve a function.
The compiled module is `pyrmathgum._native_pyo3`.
The ctypes layer loads the C library.
`import pyrmathgum` uses the compiled module for each function that it has.
It uses the ctypes layer for the other functions.
It uses the ctypes layer for all functions when the compiled module is absent.
Both layers raise the same error classes.

```python
import pyrmathgum as g

print(g._native_pyo3 is not None)
print(g.normal_cdf.__module__)
print(g.monte_carlo_fixed.__module__)
```

`g._native_pyo3` is `None` when the compiled module is absent.
The attribute `__module__` of a function names the layer that serves it.
`pyrmathgum.__version__` is the version of the loaded C library.

## Differences from the Rust API

The Python functions have the names of the Rust functions of the core.
A Rust function returns a `Result`.
A Python function raises an exception instead.
A function that returns several values returns a `tuple` with a fixed field order.
For example, `type_a_evaluation` returns the mean, the standard deviation, the standard uncertainty of the mean and the degrees of freedom.
The argument `work` of `uncertainty_budget` is accepted and not used.
The C library supplies its own workspace.
Python float arithmetic does not round steps to f32.
A callback of an `_f32` function must round its own steps to reproduce the bits of the core.

## Source package and free-threaded Python

The source package holds the Rust sources and no built C library: the C functions are linked into the module file `_native_pyo3`, and the ctypes layer loads them from that file when no other C library is found.
The wheel for free-threaded Python (3.14t) is built with `--no-default-features --features free-threaded`, because the abi3 wheels cannot serve that build.
`tools/gen_keep.py` writes the list of C functions that the module keeps, and the gate checks it.
