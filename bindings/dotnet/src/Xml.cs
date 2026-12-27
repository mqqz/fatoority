using System;

namespace Fatoora;

#nullable enable

/// <summary>Options for <see cref="Xml.ValidateZatca"/>. Leave out what you do not need.</summary>
public sealed class ZatcaValidationOptions
{
    /// <summary>
    /// The hash of the invoice before this one. Without it the stage
    /// <see cref="ZatcaStage.PreviousInvoiceHash"/> has the status
    /// <see cref="ZatcaStageStatus.ContextRequired"/>, and the report is incomplete.
    /// </summary>
    public string? PreviousInvoiceHash { get; init; }

    /// <summary>The time for the time-dependent rules; now if null.</summary>
    public DateTimeOffset? EvaluatedAt { get; init; }
}

public partial class Xml
{
    /// <summary>Runs ZATCA's validation rules locally and reports every finding.</summary>
    /// <remarks>
    /// An invoice with errors does not throw: check <see cref="ZatcaValidationReport.IsValid"/>.
    /// </remarks>
    /// <exception cref="FatooraException">Validation could not be completed.</exception>
    public static ZatcaValidationReport ValidateZatca(string xml, ZatcaValidationOptions? options = null) =>
        ValidateZatcaWithPreviousInvoiceHash(
            xml, options?.PreviousInvoiceHash, options?.EvaluatedAt is { } time ? FatooraTime.Format(time) : null);
}
