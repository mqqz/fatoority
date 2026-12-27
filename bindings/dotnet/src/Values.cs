using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.Globalization;
using System.Linq;

namespace Fatoora;

#nullable enable

/// <summary>Exact conversions between <see cref="decimal"/> and the native decimal text.</summary>
/// <remarks>
/// The native decimal and <see cref="decimal"/> share the 96-bit mantissa and
/// 0-28 scale range, so the invariant-culture text round trip is lossless.
/// </remarks>
internal static class FatooraDecimal
{
    private const NumberStyles Style = NumberStyles.AllowLeadingSign | NumberStyles.AllowDecimalPoint;

    internal static string Format(decimal value) => value.ToString(CultureInfo.InvariantCulture);

    // Generated code calls this only after a null check.
    internal static string Format(decimal? value) => Format(value!.Value);

    internal static decimal Parse(string value) => decimal.Parse(value, Style, CultureInfo.InvariantCulture);
}

/// <summary>Times as the RFC 3339 text that the native library reads.</summary>
internal static class FatooraTime
{
    internal static string Format(DateTimeOffset time) =>
        time.ToString("yyyy-MM-dd'T'HH:mm:ss.fffffffzzz", CultureInfo.InvariantCulture);
}

/// <summary>Copies native objects into plain data and releases them.</summary>
internal static class PlainData
{
    internal static TData Copy<T, TData>(T native, Func<T, TData> copy) where T : IDisposable
    {
        using (native) return copy(native);
    }

    internal static TData? Optional<T, TData>(T? native, Func<T, TData> copy)
        where T : class, IDisposable where TData : class =>
        native is null ? null : Copy(native, copy);

    /// <summary>The items for which <paramref name="include"/> is true, or all of them.</summary>
    internal static IReadOnlyList<TData> List<T, TData>(
        nuint length, Func<nuint, T> item, Func<T, TData> copy, Func<nuint, bool>? include = null)
    {
        var items = new List<TData>();
        for (nuint index = 0; index < length; index++)
        {
            if (include is not null && !include(index)) continue;
            var native = item(index);
            using (native as IDisposable) items.Add(copy(native));
        }
        return new PlainList<TData>(items);
    }
}

/// <summary>
/// The exact value of a plain copy, to make the native object again. It has no part in the equality of the
/// copy, which compares what you can read: 15 and 15.00 are equal there, but not in this text.
/// </summary>
internal readonly struct ExactJson(string text) : IEquatable<ExactJson>
{
    internal string Text { get; } = text;

    public bool Equals(ExactJson other) => true;

    public override bool Equals(object? other) => other is ExactJson;

    public override int GetHashCode() => 0;
}

/// <summary>A read-only list that is equal to another one with equal items, as the records in it are.</summary>
internal sealed class PlainList<T>(IList<T> items) : ReadOnlyCollection<T>(items)
{
    public override bool Equals(object? other) => other is PlainList<T> list && this.SequenceEqual(list);

    public override int GetHashCode()
    {
        var hash = new HashCode();
        foreach (var item in this) hash.Add(item);
        return hash.ToHashCode();
    }

    public override string ToString() => $"[{string.Join(", ", this)}]";
}
