import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { HttpResponse, InvoiceOperation, ValidationResponse } from 'fatoority';

// --8<-- [start:store]
/** Keep an answer, also one that broke off or is too large. A database row with six columns works as well. */
function store(operation, response) {
  writeFileSync('response.body', response.body);
  writeFileSync('response.txt', JSON.stringify([
    operation.value, response.status, response.isComplete, response.exceededLimit, response.retryAfterMs]));
}

/**
 * Read the answer again. This needs no client, invoice or credentials. An incomplete answer
 * throws the same kind of error as before, and never gives the outcome of the part that arrived.
 */
function load() {
  const [operation, status, isComplete, exceededLimit, retryAfterMs] = JSON.parse(readFileSync('response.txt', 'utf8'));
  // An error keeps how long the server asked you to wait.
  const headers = retryAfterMs === null ? {} : { 'retry-after': String(retryAfterMs / 1000) };
  const response = new HttpResponse(status, headers, readFileSync('response.body'), { isComplete, exceededLimit });
  return ValidationResponse.decodeResponse(InvoiceOperation[operation], response);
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
