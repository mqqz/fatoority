using System.Collections.Generic;

namespace Fatoora;

#nullable enable

public partial class BytesList
{
#pragma warning disable CS0618 // The list replaces these members.
    /// <summary>Copies all the values. The arrays stay valid after <see cref="Dispose"/>.</summary>
    /// <exception cref="FatooraException"></exception>
    public IReadOnlyList<byte[]> ToList() => PlainData.List(Len, Get, item => item.ToArray());
#pragma warning restore CS0618
}
