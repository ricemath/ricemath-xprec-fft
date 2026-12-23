package xprecfft_test

import (
	"errors"
	"fmt"

	xprecfft "github.com/ricemath/ricemath-xprec-fft/go"
)

func ExampleUnit() {
	// docs:start
	p, err := xprecfft.Unit(0, 1)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("cos = %.10g\n", p.Re.Hi())
	fmt.Printf("sin = %.10g\n", p.Im.Hi())
	// docs:end

	// Output:
	// cos = 1
	// sin = 0
}

func ExampleConvolveScratchLen() {
	n, err := xprecfft.ConvolveScratchLen(1, 1)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("scratch length = %d\n", n)
	// Output:
	// scratch length = 7
}

func Example_errors() {
	// docs:start
	_, err := xprecfft.Unit(1, 0)
	fmt.Println(errors.Is(err, xprecfft.ErrInvalidInput))
	var bad *xprecfft.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("name = %s\n", bad.Name)
		fmt.Printf("reason = %s\n", bad.Reason)
	}
	// docs:end

	// Output:
	// true
	// name = n
	// reason = must not be 0
}
