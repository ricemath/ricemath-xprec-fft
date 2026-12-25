using RiceMath.XprecFft;

DoubleDouble[] a = [FftLibrary.From(1), FftLibrary.From(2), FftLibrary.From(3)];
DoubleDouble[] b = [FftLibrary.From(0), FftLibrary.From(1), FftLibrary.From(0.5)];
DoubleDouble[] product = FftLibrary.Convolve(a, b);
Console.WriteLine(string.Join(" ", product.Select(p => p.Hi.ToString("0.0", System.Globalization.CultureInfo.InvariantCulture))));

try
{
    FftLibrary.Convolve([], b);
}
catch (XprecFftException e)
{
    Console.WriteLine($"{e.Kind} {e.Name}");
}
