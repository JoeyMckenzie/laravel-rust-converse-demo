import { defineConfig, devices } from '@playwright/test';

const port = Number(process.env.E2E_PORT ?? 8100);
const reverbPort = Number(process.env.E2E_REVERB_PORT ?? 8180);
const baseURL = `http://127.0.0.1:${port}`;

// The app and its own Reverb share these, so live channels run end to end without touching a dev server's...
const reverb = {
    BROADCAST_CONNECTION: 'reverb',
    REVERB_APP_ID: 'converse-e2e',
    REVERB_APP_KEY: 'converse-e2e-key',
    REVERB_APP_SECRET: 'converse-e2e-secret',
    REVERB_HOST: '127.0.0.1',
    REVERB_PORT: String(reverbPort),
    REVERB_SCHEME: 'http',
    VITE_REVERB_APP_KEY: 'converse-e2e-key',
    VITE_REVERB_HOST: '127.0.0.1',
    VITE_REVERB_PORT: String(reverbPort),
    VITE_REVERB_SCHEME: 'http',
};

export default defineConfig({
    testDir: 'e2e',
    // Every test resets the one e2e database, so tests run one at a time...
    workers: 1,
    forbidOnly: !!process.env.CI,
    retries: process.env.CI ? 1 : 0,
    reporter: process.env.CI ? [['github'], ['html', { open: 'never' }]] : 'list',
    use: {
        baseURL,
        trace: 'retain-on-failure',
        screenshot: 'only-on-failure',
    },
    projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }],
    webServer: [
        {
            command: 'cargo run --quiet -- reverb:start',
            port: reverbPort,
            reuseExistingServer: !process.env.CI,
            timeout: 600_000,
            stdout: 'pipe',
            env: { ...reverb, REVERB_SERVER_HOST: '127.0.0.1', REVERB_SERVER_PORT: String(reverbPort) },
        },
        {
            command: 'cargo run --quiet -- migrate --force && cargo run --quiet',
            url: `${baseURL}/up`,
            reuseExistingServer: !process.env.CI,
            timeout: 600_000,
            stdout: 'pipe',
            // Overrides `.env` so the suite gets its own database, Redis databases, and queue, and never touches demo data...
            env: {
                APP_ENV: 'e2e',
                APP_URL: baseURL,
                SERVER_PORT: String(port),
                DATABASE_URL: process.env.E2E_DATABASE_URL ?? 'postgres://postgres@127.0.0.1/laravel_e2e',
                REDIS_DB: '14',
                REDIS_CACHE_DB: '15',
                QUEUE_CONNECTION: 'sync',
                BCRYPT_ROUNDS: '4',
                MAIL_MAILER: 'smtp',
                MAIL_HOST: '127.0.0.1',
                MAIL_PORT: '1025',
                MAILPIT_URL: process.env.MAILPIT_URL ?? 'http://127.0.0.1:8025',
                ...reverb,
            },
        },
    ],
});
