import { defineConfig, devices } from '@playwright/test';
import { ORIGIN, PORT } from './e2e/origin.ts';

// Serves the production build, as `npm run build` makes it, with the WebAssembly files the browser
// engine loads (`npm run wasm`; `npm run build` itself does not need Rust). Both are made first,
// so that the tests never run on an old build; only the CI job, whose earlier steps have just made
// them (strictly: a release that does not compile fails there), sets E2E_PREBUILT=1 to serve
// `dist/` as it is.
const serve = `npm run preview -- --host 127.0.0.1 --port ${PORT} --strictPort`;
const prebuilt = process.env.E2E_PREBUILT === '1';

export default defineConfig({
  testDir: 'e2e',
  // No retries: a flaky test must fail, not hide.
  retries: 0,
  forbidOnly: !!process.env.CI,
  // In CI, the github reporter turns each failure into an annotation, readable
  // without the job's log.
  reporter: process.env.CI ? [['list'], ['github']] : [['html', { open: 'never' }]],
  use: {
    baseURL: ORIGIN,
    trace: 'retain-on-failure',
  },
  projects: [
    {
      // The pages against a mocked API: the front end must use the server's engine, which these
      // tests mock. `preview` has no /api, so left alone the page would choose the browser engine
      // (src/engine/detect.ts); the key forces the server's.
      name: 'chromium',
      testIgnore: [
        'browser-engine.spec.ts',
        'kept.spec.ts',
        'offline.spec.ts',
        'ice-and-fire*.spec.ts',
      ],
      use: {
        ...devices['Desktop Chrome'],
        storageState: {
          cookies: [],
          origins: [{ origin: ORIGIN, localStorage: [{ name: 'studio.engine', value: 'server' }] }],
        },
      },
    },
    {
      // The browser engine, as GitHub Pages serves it: static files, no API, no mocks. A game's
      // spec that needs the real rules (a record read by the rules program) runs here too.
      name: 'browser-engine',
      testMatch: [
        'browser-engine.spec.ts',
        'kept.spec.ts',
        'offline.spec.ts',
        'ice-and-fire*.spec.ts',
      ],
      use: { ...devices['Desktop Chrome'] },
    },
  ],
  webServer: {
    command: prebuilt ? serve : `npm run wasm && npm run build && ${serve}`,
    url: ORIGIN,
    reuseExistingServer: false,
    // Compiling the rules and every release to WebAssembly comes first.
    timeout: prebuilt ? 30_000 : 300_000,
  },
});
