import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { InvoiceOperation, ValidationResponse } from 'fatoority';

// --8<-- [start:store]
/** Keep an answer. A database row with three columns works as well. */
function store(operation, status, body) {
  writeFileSync('response.body', body);
  writeFileSync('response.txt', `${operation.value} ${status}`);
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
  // This is where your HTTP client gets ZATCA's answer. We made this one up.
  const body = `{"validationResults": {"status": "WARNING", "warningMessages": [{"code": "BR-KSA-98"}]},
                "reportingStatus": "REPORTED"}`;
  store(InvoiceOperation.Reporting, 200, new TextEncoder().encode(body));
  console.log('Stored the answer. Run this again to read it.');
}
