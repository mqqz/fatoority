using System;

namespace Fatoora;

#nullable enable

public partial class InvoiceBuilder
{
    /// <summary>Sets the time of issue.</summary>
    /// <remarks>
    /// The invoice states the time in Riyadh time and whole seconds, whatever its offset. A
    /// fraction of a second is dropped, not rounded.
    /// </remarks>
    /// <exception cref="FatooraException"></exception>
    public void SetIssueDatetime(DateTimeOffset value) => SetIssueDatetimeRfc3339(FatooraTime.Format(value));

    /// <summary>Sets the time of issue to a UTC or local time.</summary>
    /// <remarks>
    /// As with a <see cref="DateTimeOffset"/>, the invoice states the time in Riyadh time, and a
    /// fraction of a second is dropped.
    /// </remarks>
    /// <exception cref="ArgumentException">
    /// The <see cref="DateTime.Kind"/> is <see cref="DateTimeKind.Unspecified"/>, as it often is for a value
    /// from a database. Say which time it is with <see cref="DateTime.SpecifyKind"/> or a
    /// <see cref="DateTimeOffset"/>.
    /// </exception>
    /// <exception cref="FatooraException"></exception>
    public void SetIssueDatetime(DateTime value)
    {
        if (value.Kind == DateTimeKind.Unspecified)
            throw new ArgumentException("The Kind must be Utc or Local, not Unspecified.", nameof(value));
        SetIssueDatetime(new DateTimeOffset(value));
    }
}
