import type { Browser, BrowserContext, Page } from '@playwright/test';

import {
    channelPath,
    createUser,
    createWorkspace,
    expect,
    postMessage,
    signIn,
    test,
    type Workspace,
} from './fixtures';

let workspace: Workspace;
// Other people's tabs stay subscribed until closed, and the next test reuses their IDs...
const others: BrowserContext[] = [];

test.beforeEach(async ({ request }) => {
    await createUser(request, { name: 'Ada Lovelace', email: 'ada@example.com' });
    await createUser(request, { name: 'Grace Hopper', email: 'grace@example.com' });
    workspace = await createWorkspace(request, {
        name: 'Analytical Engine',
        owner: 'ada@example.com',
        members: ['grace@example.com'],
        channels: ['random'],
    });
});

test.afterEach(async () => {
    await Promise.all(others.splice(0).map((context) => context.close()));
});

test('messages, typing, and unread badges arrive without a refresh', async ({ page, browser }) => {
    await signIn(page, 'ada@example.com');
    await page.goto(channelPath(workspace, 'general'));
    const grace = await openAs(browser, 'grace@example.com', channelPath(workspace, 'general'));

    await grace.getByRole('textbox', { name: 'Message input' }).pressSequentially('Found a moth');
    await expect(page.getByText('Grace Hopper is typing…')).toBeVisible();

    await grace.getByRole('textbox', { name: 'Message input' }).press('Enter');
    await expect(page.getByRole('article').filter({ hasText: 'Found a moth' })).toContainText('Grace Hopper');
    await expect(page.getByText('Grace Hopper is typing…')).toBeHidden();

    await grace.goto(channelPath(workspace, 'random'));
    await postMessage(grace, 'Taped it into the logbook.');
    await expect(sidebarLink(page, 'random')).toHaveText('# random1');
    await expect(sidebarLink(page, 'general')).toHaveText('# general');
});

test('members see who else has the workspace open', async ({ page, browser }) => {
    await signIn(page, 'ada@example.com');
    await page.goto(`/workspaces/${workspace.slug}/members`);
    await expect(page.getByRole('img', { name: 'Grace Hopper', exact: true })).toBeVisible();

    const grace = await openAs(browser, 'grace@example.com', channelPath(workspace, 'general'));
    await expect(page.getByRole('img', { name: 'Grace Hopper, Online' })).toBeVisible();

    await grace.context().close();
    await expect(page.getByRole('img', { name: 'Grace Hopper', exact: true })).toBeVisible();
});

/** Opens `path` signed in as someone else, in a browser context of their own. */
async function openAs(browser: Browser, email: string, path: string): Promise<Page> {
    const context = await browser.newContext({ baseURL: test.info().project.use.baseURL });
    others.push(context);
    const page = await context.newPage();
    await signIn(page, email);
    await page.goto(path);
    return page;
}

function sidebarLink(page: Page, channel: string) {
    return page.getByRole('navigation').getByRole('link', { name: new RegExp(`# ${channel}`) });
}
