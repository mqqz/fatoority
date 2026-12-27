import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { HttpResponse, InvoiceOperation, ValidationResponse } from 'fatoority';

// --8<-- [start:store]
/** Keep an answer, also one that broke off. A database row with four columns works as well. */
function store(operation, response) {
  writeFileSync('response.body', response.body);
  writeFileSync('response.txt', `${operation.value} ${response.status} ${response.isComplete}`);
}

/**
 * Read the answer again. This needs no client, invoice or credentials. An answer that broke
 * off throws an error, and never gives the outcome of the part that arrived.
 */
function load() {
  const [operation, status, isComplete] = readFileSync('response.txt', 'utf8').split(' ');
  const response = new HttpResponse(
    Number(status), {}, readFileSync('response.body'), { isComplete: isComplete === 'true' });
  return ValidationResponse.decodeHttpResponse(InvoiceOperation[operation], response);
}
// --8<-- [end:store]

if (existsSync('response.txt')) {
  const response = load();
  console.log('Outcome:', response.outcome.value);
  const results = response.validationResults();
  for (const message of results.warnings()) console.log('Warning:', message.code);
} else {
  // `client.send(request)` gives you ZATCA's answer. We made this one up.
  const body = `{"validationResults": {"status": "WARNING", "warningMessages": [{"code": "BR-KSA-98"}]},
                "reportingStatus": "REPORTED"}`;
  store(InvoiceOperation.Reporting, new HttpResponse(200, {}, new TextEncoder().encode(body)));
  console.log('Stored the answer. Run this again to read it.');
}
