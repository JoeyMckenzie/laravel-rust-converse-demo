import { test as base, expect, type APIRequestContext, type APIResponse, type Page } from '@playwright/test';

interface User {
    id: number;
    name: string;
    email: string;
}

interface Channel {
    id: number;
    name: string;
}

interface Workspace {
    slug: string;
    name: string;
    channels: Channel[];
}

interface Email {
    subject: string;
    text: string;
    html: string;
}

/** Every test starts from an empty e2e database. */
const test = base.extend<{ resetDatabase: void }>({
    resetDatabase: [
        async ({ request }, use) => {
            await ok(request.post('/e2e/database'));
            await use();
        },
        { auto: true },
    ],
});

/**
 * An address no earlier run has used, since Mailpit keeps mail between runs. The part before the
 * `@` stays as given, because that is the user's @mention handle.
 */
const freshEmail = (handle: string): string => {
    return `${handle}@run-${Date.now()}-${Math.floor(Math.random() * 1e6)}.example.com`;
};

const seed = async (request: APIRequestContext, seeder: string): Promise<void> => {
    await ok(request.post('/e2e/database', { data: { seeder } }));
};

const createUser = async (
    request: APIRequestContext,
    user: { name: string; email: string; unverified?: boolean },
): Promise<User> => {
    return ok<User>(request.post('/e2e/users', { data: user }));
};

const createWorkspace = async (
    request: APIRequestContext,
    workspace: { name: string; owner: string; members?: string[]; channels?: string[] },
): Promise<Workspace> => {
    const created = await ok<{ workspace: Workspace; channels: Channel[] }>(
        request.post('/e2e/workspaces', { data: workspace }),
    );
    return { ...created.workspace, channels: created.channels };
};

/** Adds `count` messages to a channel at once, numbering `{n}` in `body` from 1. */
const createMessages = async (
    request: APIRequestContext,
    messages: { channel: number; author: string; body: string; count: number },
): Promise<number[]> => {
    const created = await ok<{ ids: number[] }>(request.post('/e2e/messages', { data: messages }));
    return created.ids;
};

/** Signs the page's browser context in, so its next visit is already authenticated. */
const signIn = async (page: Page, email: string): Promise<void> => {
    await ok(page.request.post('/e2e/sessions', { data: { email } }));
};

/** Waits for the newest email Mailpit caught for `to`. */
const latestEmail = async (request: APIRequestContext, to: string): Promise<Email> => {
    let email: Email | undefined;
    await expect
        .poll(
            async () => {
                const response = await request.get('/e2e/mail', { params: { to } });
                if (response.ok()) email = await response.json();
                return response.status();
            },
            { message: `an email to ${to}`, timeout: 10_000 },
        )
        .toBe(200);
    return email!;
};

/** The first link in an email's plain-text body that starts with `prefix`. */
const linkIn = (email: Email, prefix: string): string => {
    const link = email.text.match(/https?:\/\/\S+/g)?.find((url) => new URL(url).pathname.startsWith(prefix));
    if (!link) throw new Error(`No ${prefix} link in "${email.subject}":\n${email.text}`);
    return link;
};

/** Sends a message from the channel's composer and waits for it to show. */
const postMessage = async (page: Page, text: string): Promise<void> => {
    const composer = page.getByRole('textbox', { name: 'Message input' });
    await composer.fill(text);
    await composer.press('Enter');
    await expect(page.getByText(text)).toBeVisible();
};

const channelPath = (workspace: Workspace, name: string): string => {
    const channel = workspace.channels.find((candidate) => candidate.name === name);
    if (!channel) throw new Error(`${workspace.name} has no #${name}`);
    return `/workspaces/${workspace.slug}/channels/${channel.id}`;
};

const ok = async <T>(pending: Promise<APIResponse>): Promise<T> => {
    const response = await pending;
    if (!response.ok()) {
        throw new Error(`${response.url()} answered ${response.status()}: ${await response.text()}`);
    }
    return (await response.json()) as T;
};

export {
    channelPath,
    createMessages,
    createUser,
    createWorkspace,
    expect,
    freshEmail,
    latestEmail,
    linkIn,
    postMessage,
    seed,
    signIn,
    test,
};
export type { Channel, Email, User, Workspace };
