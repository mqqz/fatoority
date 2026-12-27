package com.fatoora

import java.time.OffsetDateTime

/** Options for [Xml.validateZatca]. Leave out what you do not need. */
class ZatcaValidationOptions @JvmOverloads constructor(
    /**
     * The hash of the invoice before this one. Without it the stage
     * [ZatcaStage.PreviousInvoiceHash] has the status [ZatcaStageStatus.ContextRequired], and the
     * report is incomplete.
     */
    val previousInvoiceHash: String? = null,
    /** The time for the time-dependent rules, now if null. */
    val evaluatedAt: OffsetDateTime? = null,
)
