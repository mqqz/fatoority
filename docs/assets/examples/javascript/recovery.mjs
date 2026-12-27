import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { HttpResponse, InvoiceOperation, ValidationResponse } from 'fatoority';

// --8<-- [start:store]
/** Keep an answer. A database row with three columns works as well. */
function store(operation, response) {
  if (!response.isComplete) return; // It broke off, so it proves nothing. Send the same signed XML again.
  writeFileSync('response.body', response.body);
  writeFileSync('response.txt', `${operation.value} ${response.status}`);
}

/** Read the answer again. This needs no client, invoice or credentials. */
function load() {
  const [operation, status] = readFileSync('response.txt', 'utf8').split(' ');
  return ValidationResponse.decodeResponse(
    InvoiceOperation[operation], Number(status), readFileSync('response.body'));
}
// --8<-- [end:store]

if (existsSync('response.txt')) {
  const response = load();
  console.log('Outcome:', response.outcome.value);
  const results = response.validationResults();
  for (let i = 0; i < results.warningLen; i++) console.log('Warning:', results.warningMessage(i).code);
} else {
  // `client.send(request)` gives you ZATCA's answer. We made this one up.
  const body = `{"validationResults": {"status": "WARNING", "warningMessages": [{"code": "BR-KSA-98"}]},
                "reportingStatus": "REPORTED"}`;
  store(InvoiceOperation.Reporting, new HttpResponse(200, {}, new TextEncoder().encode(body)));
  console.log('Stored the answer. Run this again to read it.');
}
