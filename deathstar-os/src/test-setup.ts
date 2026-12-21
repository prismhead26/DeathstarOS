import { afterEach, beforeEach, vi } from 'vitest';

// Any console.error during a test fails it, so swallowed errors can't hide.
// A test that expects one mocks console.error itself.
beforeEach(() => {
  vi.spyOn(console, 'error').mockImplementation((...args: unknown[]) => {
    throw new Error(`console.error during test: ${args.map(String).join(' ')}`);
  });
});
afterEach(() => vi.restoreAllMocks());
