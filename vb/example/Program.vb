Imports System
Imports RiceMath.XprecFft

Module Example
    Sub Main()
        Dim a As DoubleDouble() = {FftLibrary.From(1.0), FftLibrary.From(2.0), FftLibrary.From(3.0)}
        Dim b As DoubleDouble() = {FftLibrary.From(0.0), FftLibrary.From(1.0), FftLibrary.From(0.5)}
        Dim parts As New System.Collections.Generic.List(Of String)
        For Each p As DoubleDouble In FftLibrary.Convolve(a, b)
            parts.Add(p.Hi.ToString("0.0", System.Globalization.CultureInfo.InvariantCulture))
        Next
        Console.WriteLine(String.Join(" ", parts))

        Try
            FftLibrary.Convolve(New DoubleDouble() {}, b)
        Catch e As XprecFftException
            Console.WriteLine("{0} {1}", e.Kind, e.Name)
        End Try
    End Sub
End Module
