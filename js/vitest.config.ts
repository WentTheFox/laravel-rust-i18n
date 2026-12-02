import { defineConfig } from 'vitest/config';

export default defineConfig({
    test: {
        include: ['src/**/*.test.ts'],
        coverage: {
            provider: 'v8',
            include: ['src/**/*.ts'],
            exclude: ['src/**/*.test.ts'],
            reporter: ['text'],
            // Every line and branch of the package is exercised; a change that adds untested code fails the run
            thresholds: { statements: 100, branches: 100, functions: 100, lines: 100 },
        },
    },
});
