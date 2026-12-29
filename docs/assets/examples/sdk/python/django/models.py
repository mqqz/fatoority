"""Devices with their place in the invoice chain, and the invoices they issue."""
from django.db import models


class Device(models.Model):
    name = models.CharField(max_length=100, unique=True)
    # The counter and hash of the last invoice. No invoice yet: 0 and "".
    last_counter = models.PositiveBigIntegerField(default=0)
    last_hash = models.CharField(max_length=44, blank=True)


class IssuedInvoice(models.Model):
    device = models.ForeignKey(Device, on_delete=models.PROTECT)
    counter = models.PositiveBigIntegerField()
    invoice_id = models.CharField(max_length=100, unique=True)
    uuid = models.UUIDField(unique=True)
    invoice_hash = models.CharField(max_length=44)
    qr_code = models.TextField()  # Text to draw as the receipt's QR code.
    xml = models.TextField()  # Send exactly this text to ZATCA.
    reported_at = models.DateTimeField(null=True)

    class Meta:
        constraints = [
            models.UniqueConstraint(
                fields=["device", "counter"], name="one_invoice_per_counter"
            ),
        ]
