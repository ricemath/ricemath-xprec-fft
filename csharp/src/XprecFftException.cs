using System.Text;

namespace RiceMath.XprecFft;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An argument breaks an input rule.</summary>
    InvalidInput = 1,

    /// <summary>A slice has the wrong length.</summary>
    Length = 2,

    /// <summary>A result, or an exact intermediate value, does not fit.</summary>
    Overflow = 3,

    /// <summary>A pointer was null.</summary>
    NullPointer = 4,

    /// <summary>The library found an internal fault.</summary>
    Internal = 5,
}

/// <summary>The only exception of the library. It carries the fields of the C error detail.</summary>
public sealed class XprecFftException : Exception
{
    /// <summary>Make an error from its kind, the name of the argument and the reason.</summary>
    public XprecFftException(ErrorKind kind, string name, string reason)
        : base($"{kind}: {name}: {reason}")
    {
        Kind = kind;
        Name = name;
        Reason = reason;
    }

    /// <summary>The kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The name of the argument that caused the error.</summary>
    public string Name { get; }

    /// <summary>The rule that the argument broke.</summary>
    public string Reason { get; }

    internal static XprecFftException FromNative(int status, in Detail detail)
    {
        ErrorKind kind = status is >= 1 and <= 5 ? (ErrorKind)status : ErrorKind.Internal;
        return new XprecFftException(kind, Text(detail.Name), Text(detail.Reason));
    }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }
}
