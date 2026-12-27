using System;

namespace Fatoora;

#nullable enable

public partial class InvoiceBuilder
{
    /// <summary>Sets the time of issue.</summary>
    /// <remarks>
    /// ZATCA's format is UTC in whole seconds. The time is converted to UTC, and a fraction of a
    /// second is dropped, not rounded. A <see cref="DateTime"/> converts to
    /// <see cref="DateTimeOffset"/> by itself, and .NET then reads one without a
    /// <see cref="DateTime.Kind"/> as the local time of the machine.
    /// </remarks>
    /// <exception cref="FatooraException"></exception>
    public void SetIssueDatetime(DateTimeOffset value) => SetIssueDatetimeRfc3339(FatooraTime.Format(value));
}
