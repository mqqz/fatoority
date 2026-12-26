namespace Fatoora;

public enum InvoiceOperation : int
{
    Reporting = 0,
    Clearance = 1,
    Compliance = 2,
    /// <summary>
    /// Reporting of a standard invoice while ZATCA has disabled clearance. Unlike for a simplified
    /// invoice, HTTP 409 is an error.
    /// </summary>
    StandardReporting = 3,
}