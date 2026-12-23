package xprecfft

import (
	"errors"
	"fmt"
)

// Sentinel errors, one for each variant of the Rust Error enum.
var (
	// ErrInvalidInput matches an InvalidInputError.
	ErrInvalidInput = errors.New("invalid input")
	// ErrLength matches a LengthError.
	ErrLength = errors.New("wrong length")
	// ErrOverflow matches an OverflowError.
	ErrOverflow = errors.New("overflow")
	// ErrWrite matches a WriteError.
	ErrWrite = errors.New("write error")
)

// InvalidInputError is the Rust Error::InvalidInput.
type InvalidInputError struct {
	Name, Reason string
}

// Error gives the text of the Rust Display.
func (e *InvalidInputError) Error() string { return fmt.Sprintf("%s: %s", e.Name, e.Reason) }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// LengthError is the Rust Error::Length.
type LengthError struct {
	Name            string
	Expected, Found int
}

// Error gives the text of the Rust Display.
func (e *LengthError) Error() string {
	return fmt.Sprintf("%s: length %d, expected %d", e.Name, e.Found, e.Expected)
}

// Is reports whether target is ErrLength.
func (e *LengthError) Is(target error) bool { return target == ErrLength }

// OverflowError is the Rust Error::Overflow.
type OverflowError struct {
	Function string
}

// Error gives the text of the Rust Display.
func (e *OverflowError) Error() string {
	return fmt.Sprintf("%s: the value does not fit", e.Function)
}

// Is reports whether target is ErrOverflow.
func (e *OverflowError) Is(target error) bool { return target == ErrOverflow }

// WriteError is the Rust Error::Write.
type WriteError struct{}

// Error gives the text of the Rust Display.
func (e *WriteError) Error() string { return "the writer reported an error" }

// Is reports whether target is ErrWrite.
func (e *WriteError) Is(target error) bool { return target == ErrWrite }
