// Every entry point of the built package must load in plain Node ESM, without a bundler (SSR, scripts, tests).
// Run `pnpm run build` first; `pnpm run load:smoke` runs this.
for (const entry of ['index', 'vue', 'react', 'inertia-vue', 'inertia-react']) {
    const exports = await import(`../dist/${entry}.js`);

    if (Object.keys(exports).length === 0) {
        throw new Error(`${entry} exports nothing`);
    }

    console.log(`${entry}: ${Object.keys(exports).join(', ')}`);
}
