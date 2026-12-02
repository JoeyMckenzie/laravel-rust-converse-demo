import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vite-plus/test';

import { render, type Route } from './generate-routes';

const routes: Route[] = [
    {
        methods: ['HEAD', 'GET'],
        uri: '/workspaces/{workspace}/channels/{channel}',
        handler: 'app::http::handlers::workspaces::channels::show',
    },
    {
        methods: ['POST'],
        uri: '/workspaces/{workspace}/channels/{channel}/messages',
        handler: 'app::http::handlers::workspaces::channels::messages::store',
    },
    { methods: ['GET', 'HEAD'], uri: '/forgot-password', handler: 'app::http::handlers::password_reset_links::create' },
    { methods: ['DELETE'], uri: '/logout', handler: 'app::http::handlers::sessions::destroy' },
    { methods: ['POST'], uri: '/e2e/seed', handler: 'app::http::handlers::e2e::seeds::store' },
    { methods: ['GET', 'HEAD'], uri: '/up', handler: 'laravel::health::show' },
];

interface Helpers {
    [name: string]: Helpers & ((params?: Record<string, string | number>) => { url: string; method: string });
}

// Vitest only loads modules under the project root, so the generated file goes in node_modules rather than /tmp.
const directory = mkdtempSync(join(import.meta.dirname, '../node_modules/.routes-test-'));
let helpers: Helpers;

// Imports the generated source as a real module, so the tests check what callers get rather than the text.
beforeAll(async () => {
    const file = join(directory, 'routes.ts');
    writeFileSync(file, render(routes));
    helpers = (await import(/* @vite-ignore */ file)) as Helpers;
});

afterAll(() => rmSync(directory, { recursive: true }));

describe('route helper generator', () => {
    it('nests helpers by handler module, leaving out e2e fixtures and non-app handlers', () => {
        expect(Object.keys(helpers).sort()).toEqual(['passwordResetLinks', 'sessions', 'workspaces']);
        expect(helpers.passwordResetLinks.create()).toEqual({ url: '/forgot-password', method: 'get' });
        expect(helpers.workspaces.channels.messages.store({ workspace: 'acme', channel: 7 })).toEqual({
            url: '/workspaces/acme/channels/7/messages',
            method: 'post',
        });
    });

    it('uses the non-HEAD method in lowercase', () => {
        expect(helpers.sessions.destroy().method).toBe('delete');
        expect(helpers.workspaces.channels.show({ workspace: 'acme', channel: 1 }).method).toBe('get');
    });

    it('fills each parameter by name and percent-encodes it', () => {
        expect(helpers.workspaces.channels.show({ channel: 'a/b?c', workspace: 'r&d team' }).url).toBe(
            '/workspaces/r%26d%20team/channels/a%2Fb%3Fc',
        );
    });
});
