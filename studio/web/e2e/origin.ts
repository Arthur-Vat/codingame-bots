/* Where the browser tests serve the built app: a fixed port, away from Vite's dev server (5173).
   E2E_PORT sets another one, so that two working copies can run their tests at the same time. */

export const PORT = Number(process.env.E2E_PORT ?? 4173);
export const ORIGIN = `http://127.0.0.1:${PORT}`;
