import { test, expect } from 'bun:test';
import { direccionInternet } from './direccionInternet';
test('searches encode the full query and domains use HTTPS', () => {
  expect(direccionInternet('clima Costa Rica & lluvia')).toBe('https://www.google.com/search?q=clima%20Costa%20Rica%20%26%20lluvia');
  expect(direccionInternet('example.com/a?q=b')).toBe('https://example.com/a?q=b');
  expect(direccionInternet('localhost:3000')).toBe('http://localhost:3000/');
  expect(direccionInternet('127.0.0.1:5173/app')).toBe('http://127.0.0.1:5173/app');
  expect(direccionInternet('http://127.0.0.1:3000/')).toBe('http://127.0.0.1:3000/');
});
test('rejects executable schemes, files, credentials and empty input', () => {
  for (const value of ['javascript:alert(1)','file:///etc/passwd','data:text/html,hello','https://user:secret@example.com','']) {
    expect(() => direccionInternet(value)).toThrow();
  }
});
