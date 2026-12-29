"""Issue one invoice, and save it with the new end of the chain."""
from django.db import transaction
from fatoora import ChainPosition

from .models import Device, IssuedInvoice
from .zatca import build_invoice, signer


def issue_invoice(device_id, invoice_id, lines):
    with transaction.atomic():
        # Other requests for this device wait here until we have saved.
        device = Device.objects.select_for_update().get(pk=device_id)
        if device.last_counter:
            position = ChainPosition.after(
                device.last_counter, device.last_hash
            )
        else:
            position = ChainPosition.first()
        signed = build_invoice(invoice_id, lines, position).sign(signer)
        # Raises IssuanceValidationError, and then nothing is saved.
        signed.validate_for_issuance(position)
        device.last_counter = position.invoice_counter
        device.last_hash = signed.invoice_hash
        device.save()
        return IssuedInvoice.objects.create(
            device=device,
            counter=position.invoice_counter,
            invoice_id=invoice_id,
            uuid=signed.uuid,
            invoice_hash=signed.invoice_hash,
            qr_code=signed.qr_code,
            xml=signed.xml,
        )
