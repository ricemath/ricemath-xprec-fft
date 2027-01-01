# Blood compiler faults

This file records compiler faults found by the port for Blood developers.
Each fault has a small source example and the full result needed to repeat it.

## Required parts of each fault section

- The smallest complete source, in a code block.
- Its complete `package.blood`, in a code block.
- The exact commands, with offline mode and the memory limit.
- The output of `blood --version`.
- The operating system, its version and the processor architecture.
- The expected output.
- The actual output, with all diagnostic messages.
- The workaround used by the port.
- Notes on other forms and input sizes that were tried.

## Faults found

No compiler fault is confirmed by this port step. No function is omitted.

## Language limit: text fields cannot be Copy

Rust stores static string references in `Error`. Blood stores text as `str`.
A type with text fields cannot derive `Copy`. This is a documented type rule.
The port keeps the text fields and equality. It passes errors by read borrow.
Use `.clone()` when a caller needs a second owned value.
Blood also has no arithmetic operator overloads. Use `add`, `sub`, `mul`,
`div` and `neg` methods for `DoubleDouble`.

This small program shows the supported text form:

```blood
namespace text_limit

@derive(Eq)
struct Error { reason: str }

pub fn main() {
    let a = Error { reason: "must be finite" }
    let b = a.clone()
    assert a == b
}
```

Its `package.blood` is:

```blood
Package { name: "text_limit", entry: "text_limit.main", caps: [] }
```

Run it in a separate clean folder:

```sh
ulimit -v 8388608
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood --version
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood check
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood run
```

The version is `blood 0.0.25 (store vintage #e480e909)`.
The expected result is a successful check and a successful run.
Adding `Copy` to the derive list is refused with `invalid_copy`:
`field name holds text, which never copies` for the port's `Error` type.
This refusal does not need a compiler workaround.
