package com.fatoora

/**
 * What ZATCA returned for a renewal. Keep the current production credentials until
 * you have the new ones.
 *
 * You own the credentials in either case, so close them when you are done.
 */
sealed class RenewalOutcome {
    /**
     * The new certificate must pass the compliance checks first. Send sample invoices
     * with [credentials], then exchange them through [ZatcaClient.requestProductionCsid].
     * They cannot report or clear invoices.
     */
    data class ComplianceRequired(val credentials: ComplianceCsid) : RenewalOutcome()

    /** The renewal is complete: [credentials] are the new production credentials. */
    data class Renewed(val credentials: ProductionCsid) : RenewalOutcome()

    internal companion object {
        /** Moves the credentials out of the native outcome and frees it. */
        operator fun invoke(raw: com.fatoora.raw.RenewalOutcome): RenewalOutcome {
            raw.owned = false
            try {
                val compliance = unwrap(raw.complianceCsid())
                return if (compliance != null) ComplianceRequired(ComplianceCsid(compliance))
                else Renewed(ProductionCsid(unwrap(raw.productionCsid())!!))
            } finally {
                com.fatoora.raw.RenewalOutcome.lib.fatoora_RenewalOutcome_destroy(raw.handle)
            }
        }
    }
}
