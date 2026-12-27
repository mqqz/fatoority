package com.fatoora

import java.time.OffsetDateTime

/**
 * Options for [Xml.validateZatca]. Leave out what you do not need.
 *
 * @property previousInvoiceHash The hash of the invoice before this one. Without it the stage
 *   [ZatcaStage.PreviousInvoiceHash] has the status [ZatcaStageStatus.ContextRequired], and the
 *   report is incomplete.
 * @property evaluatedAt The time for the time-dependent rules, now if null.
 */
class ZatcaValidationOptions @JvmOverloads constructor(val previousInvoiceHash: String? = null, val evaluatedAt: OffsetDateTime? = null)
