Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Text.RegularExpressions
Imports RiceMath.XprecFft

' A plain test program: it ends with a non-zero exit code when a test fails.
' The C library comes from RICEMATH_XPREC_FFT_LIB. The data is tests/fixtures/values.tsv,
' the file that the C# tests replay.
Module Program
    Private ReadOnly Failures As New List(Of String)

    Function Main(args As String()) As Integer
        Dim root As String = FindRoot()
        Dim lines As String() = File.ReadAllLines(Path.Combine(root, "tests", "fixtures", "values.tsv"))
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim names As New List(Of String)
        Dim bodies As New List(Of Action)
        names.Add("numbers only: add, mul, sqrt") : bodies.Add(Sub() Replay(lines, New String() {"add", "sub", "mul", "div", "sqrt"}))
        names.Add("array: convolve and rfft") : bodies.Add(Sub() Replay(lines, New String() {"convolve", "rfft"}))
        names.Add("structure: unit and dft") : bodies.Add(Sub() Replay(lines, New String() {"unit", "dft", "czt", "deconvolve"}))
        names.Add("measured number with a standard deviation") : bodies.Add(AddressOf Measured)
        names.Add("rejected input has kind and field") : bodies.Add(AddressOf Rejected)
        names.Add("function names of the page exist") : bodies.Add(Sub() PageNames(page))
        For i As Integer = 0 To names.Count - 1
            Try
                bodies(i)()
                Console.WriteLine("PASS " & names(i))
            Catch e As Exception
                Failures.Add(names(i))
                Console.WriteLine("FAIL " & names(i) & ": " & e.Message)
            End Try
        Next
        If Failures.Count = 0 Then
            Console.WriteLine("ALL PASS")
            Return 0
        End If
        Console.WriteLine("{0} FAILED", Failures.Count)
        Return 1
    End Function

    Private Function FindRoot() As String
        Dim d As DirectoryInfo = New DirectoryInfo(AppContext.BaseDirectory)
        While d IsNot Nothing AndAlso Not File.Exists(Path.Combine(d.FullName, "tests", "fixtures", "values.tsv"))
            d = d.Parent
        End While
        If d Is Nothing Then Throw New InvalidOperationException("The repository root was not found.")
        Return d.FullName
    End Function

    Private Sub Require(condition As Boolean, message As String)
        If Not condition Then Throw New InvalidOperationException(message)
    End Sub

    Private Function Numbers(text As String) As Double()
        If text.Length = 0 Then Return New Double() {}
        Return text.Split(","c).Select(Function(v) Double.Parse(v, CultureInfo.InvariantCulture)).ToArray()
    End Function

    Private Function Reals(text As String) As DoubleDouble()
        Dim v As Double() = Numbers(text)
        Dim r As New List(Of DoubleDouble)
        For i As Integer = 0 To v.Length \ 2 - 1
            r.Add(New DoubleDouble(v(2 * i), v(2 * i + 1)))
        Next
        Return r.ToArray()
    End Function

    Private Function Complexes(text As String) As ComplexDouble()
        Dim v As Double() = Numbers(text)
        Dim r As New List(Of ComplexDouble)
        For i As Integer = 0 To v.Length \ 4 - 1
            r.Add(New ComplexDouble(New DoubleDouble(v(4 * i), v(4 * i + 1)), New DoubleDouble(v(4 * i + 2), v(4 * i + 3))))
        Next
        Return r.ToArray()
    End Function

    Private Function Flat(values As IEnumerable(Of ComplexDouble)) As Double()
        Return values.SelectMany(Function(c) New Double() {c.Re.Hi, c.Re.Lo, c.Im.Hi, c.Im.Lo}).ToArray()
    End Function

    Private Function Flat(values As IEnumerable(Of DoubleDouble)) As Double()
        Return values.SelectMany(Function(d) New Double() {d.Hi, d.Lo}).ToArray()
    End Function

    ' The limit of the C# test: scale * 2^-100 on the sum of the high and the low difference.
    Private Function Compare(actual As Double(), expectedText As String, scaleText As String) As String
        Dim expected As Double() = Numbers(expectedText)
        Dim limit As Double = Double.Parse(scaleText, CultureInfo.InvariantCulture) * Math.Pow(2.0, -100)
        If actual.Length <> expected.Length Then Return "length " & actual.Length & ", expected " & expected.Length
        For i As Integer = 0 To actual.Length - 2 Step 2
            Dim difference As Double = (actual(i) - expected(i)) + (actual(i + 1) - expected(i + 1))
            If Not (Math.Abs(difference) <= limit) Then Return "item " & (i \ 2) & ": difference " & difference & " above " & limit
        Next
        Return ""
    End Function

    Private Sub Replay(lines As String(), wanted As String())
        Dim count As Integer = 0
        For Each line As String In lines.Skip(2)
            Dim column As String() = line.Split(vbTab(0))
            Dim fn As String = column(0)
            If Not wanted.Contains(fn) Then Continue For
            Dim args As String() = column(1).Split(";"c)
            Dim actual As Double()
            Select Case fn
                Case "add", "sub", "mul", "div"
                    Dim p As DoubleDouble() = Reals(args(0))
                    Dim r As DoubleDouble
                    If fn = "add" Then
                        r = FftLibrary.Add(p(0), p(1))
                    ElseIf fn = "sub" Then
                        r = FftLibrary.Sub(p(0), p(1))
                    ElseIf fn = "mul" Then
                        r = FftLibrary.Mul(p(0), p(1))
                    Else
                        r = FftLibrary.Div(p(0), p(1))
                    End If
                    actual = Flat(New DoubleDouble() {r})
                Case "sqrt"
                    actual = Flat(New DoubleDouble() {FftLibrary.Sqrt(Reals(args(0))(0))})
                Case "unit"
                    actual = Flat(New ComplexDouble() {FftLibrary.Unit(ULong.Parse(args(0), CultureInfo.InvariantCulture), ULong.Parse(args(1), CultureInfo.InvariantCulture))})
                Case "dft"
                    Dim x As ComplexDouble() = Complexes(args(1))
                    Dim forward As Boolean = args(0) = "-1"
                    Dim y As ComplexDouble() = FftLibrary.Fft(x, If(forward, Direction.Forward, Direction.Inverse))
                    If forward Then
                        actual = Flat(y)
                    Else
                        ' The fixture has no factor: undo the 1 / n of the inverse.
                        Dim n As DoubleDouble = FftLibrary.From(x.Length)
                        actual = Flat(y.Select(Function(c) New ComplexDouble(FftLibrary.Mul(c.Re, n), FftLibrary.Mul(c.Im, n))))
                    End If
                Case "rfft"
                    actual = Flat(FftLibrary.Rfft(Reals(args(0))))
                Case "convolve"
                    actual = Flat(FftLibrary.Convolve(Reals(args(0)), Reals(args(1))))
                Case "czt"
                    actual = Flat(FftLibrary.Czt(Complexes(args(3)), Double.Parse(args(0), CultureInfo.InvariantCulture), Double.Parse(args(1), CultureInfo.InvariantCulture), Integer.Parse(args(2), CultureInfo.InvariantCulture)))
                Case "deconvolve"
                    ' The fixture value holds the high parts only, and its scale is the factor.
                    Dim d As Deconvolution = FftLibrary.Deconvolve(Reals(args(0)), Reals(args(1)))
                    Dim scale As Double = Double.Parse(column(4), CultureInfo.InvariantCulture)
                    Require(Math.Abs(d.Factor / scale - 1.0) < 0.000001, "deconvolve row " & count & ": factor " & d.Factor)
                    actual = Flat(d.Value)
                    column(3) = String.Join(",", Numbers(column(3)).SelectMany(Function(v) New Double() {v, 0.0}).Select(Function(v) v.ToString("R", CultureInfo.InvariantCulture)))
                Case Else
                    Throw New InvalidOperationException("fixture function " & fn & " has no replay")
            End Select
            Dim problem As String = Compare(actual, column(3), column(4))
            Require(problem.Length = 0, fn & " row " & count & ": " & problem)
            count += 1
        Next
        Require(count > 0, "no fixture row replayed")
    End Sub

    Private Sub Measured()
        Dim a As DoubleDouble() = Enumerable.Range(0, 5).Select(Function(i) FftLibrary.From(i + 1)).ToArray()
        Dim b As DoubleDouble() = Enumerable.Range(0, 3).Select(Function(i) FftLibrary.From(2 - i)).ToArray()
        Dim sa As Double() = {0.5}
        Dim sb As Double() = {0.25}
        Dim withVariance As RealWithVariance = FftLibrary.Convolve(a, b, sa, sb)
        Require(Flat(withVariance.Value).SequenceEqual(Flat(FftLibrary.Convolve(a, b))), "values differ from the plain call")
        Require(withVariance.Variance.Length = 7 AndAlso withVariance.Variance.All(Function(v) v > 0), "variances are wrong")
        Dim x As ComplexDouble() = Enumerable.Range(0, 12).Select(Function(i) New ComplexDouble(FftLibrary.From((i * 7) Mod 5 - 2), FftLibrary.From((i * 3) Mod 4 - 1))).ToArray()
        Dim s As StdDev() = {New StdDev(0.5, 0.25)}
        Dim f As ComplexWithVariance = FftLibrary.Fft(x, Direction.Forward, s)
        Require(Flat(f.Value).SequenceEqual(Flat(FftLibrary.Fft(x, Direction.Forward))), "Fft values differ")
        Require(f.Variance.All(Function(v) v.Re > 0 AndAlso v.Im > 0), "Fft variances are not positive")
    End Sub

    Private Sub Rejected()
        Dim caught As XprecFftException = Nothing
        Try
            FftLibrary.Convolve(New DoubleDouble() {}, New DoubleDouble() {FftLibrary.From(1)})
        Catch e As XprecFftException
            caught = e
        End Try
        Require(caught IsNot Nothing, "no exception")
        Require(caught.Kind = ErrorKind.InvalidInput AndAlso caught.Name = "a" AndAlso caught.Reason.Length > 0, "wrong detail: " & caught.Message)
        Dim lengthError As XprecFftException = Nothing
        Try
            FftLibrary.Deconvolve(New DoubleDouble() {FftLibrary.From(1), FftLibrary.From(2), FftLibrary.From(3)}, New DoubleDouble() {FftLibrary.From(1), FftLibrary.From(2)})
        Catch e As XprecFftException
            lengthError = e
        End Try
        Require(lengthError IsNot Nothing AndAlso lengthError.Kind = ErrorKind.Length AndAlso lengthError.Name = "h", "length error is wrong")
    End Sub

    ' Each name in backticks in the first column of the page table is a method of the assembly.
    Private Sub PageNames(page As String)
        Dim methods As HashSet(Of String) = GetType(FftLibrary).GetMethods().Select(Function(m) m.Name).ToHashSet()
        Dim seen As Integer = 0
        For Each m As Match In Regex.Matches(page, "^\| `(\w+)(?:\(.*?\))?` \|", RegexOptions.Multiline)
            Require(methods.Contains(m.Groups(1).Value), "the page names " & m.Groups(1).Value & ", the assembly has no such method")
            seen += 1
        Next
        Require(seen >= 20, "the page table has too few rows")
    End Sub
End Module
