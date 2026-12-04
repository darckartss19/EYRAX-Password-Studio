const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const scope = vm.createContext({ TextEncoder });
vm.runInContext(fs.readFileSync(path.join(__dirname, '../ui/access-validation.js'), 'utf8'), scope);
const validate = value => scope.EyraxAccess.masterError(value);

test('short phrases are rejected before a native file selection is needed', () => {
  for (const value of ['', 'corta', 'x'.repeat(15)]) assert.match(validate(value), /demasiado corta/);
});
test('the existing core boundaries remain usable', () => {
  assert.equal(validate('x'.repeat(16)), '');
  assert.equal(validate('x'.repeat(1024)), '');
  assert.match(validate('x'.repeat(1025)), /demasiado larga/);
});
test('UTF-8 phrases use the same byte boundaries as the vault', () => {
  assert.match(validate('é'.repeat(7)), /demasiado corta/);
  assert.equal(validate('é'.repeat(8)), '');
  assert.equal(validate('🔐'.repeat(4)), '');
  assert.equal(validate('🔐'.repeat(256)), '');
  assert.match(validate('🔐'.repeat(257)), /demasiado larga/);
});
test('invalid inputs produce a message without reflecting their contents', () => {
  assert.match(validate(null), /Introduce/);
  for (const value of ['secreto07', 'q'.repeat(1025)]) assert.equal(validate(value).includes(value), false);
  assert.equal(Object.isFrozen(scope.EyraxAccess), true);
});
