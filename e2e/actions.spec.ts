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
const others: BrowserContext[] = [];

test.beforeEach(async ({ request }) => {
    await createUser(request, { name: 'Ada Lovelace', email: 'ada@example.com' });
    await createUser(request, { name: 'Grace Hopper', email: 'grace@example.com' });
    workspace = await createWorkspace(request, {
        name: 'Analytical Engine',
        owner: 'ada@example.com',
        members: ['grace@example.com'],
    });
});

test.afterEach(async () => {
    await Promise.all(others.splice(0).map((context) => context.close()));
});

test('edits, reactions, and deletes show up for everyone without a refresh', async ({ page, browser }) => {
    await signIn(page, 'grace@example.com');
    await page.goto(channelPath(workspace, 'general'));
    const ada = await openAs(browser, 'ada@example.com', channelPath(workspace, 'general'));

    // Seeing Grace type proves both tabs have joined the channel...
    await expect(async () => {
        await page.getByRole('textbox', { name: 'Message input' }).pressSequentially('F');
        await expect(ada.getByText('Grace Hopper is typing…')).toBeVisible({ timeout: 2500 });
    }).toPass();
    await page.getByRole('textbox', { name: 'Message input' }).clear();
    await postMessage(page, 'Found a moth in relay 70.');
    await expect(message(ada, 'Found a moth in relay 70.')).toBeVisible();

    await message(page, 'Found a moth in relay 70.').getByRole('button', { name: 'Message actions' }).click();
    await page.getByRole('menuitem', { name: 'Edit' }).click();
    await page.getByRole('textbox', { name: 'Edit message' }).fill('Found a moth in relay 70, panel F.');
    await page.getByRole('button', { name: 'Save' }).click();
    for (const tab of [page, ada]) {
        await expect(message(tab, 'Found a moth in relay 70, panel F.')).toContainText('(edited)');
    }

    await message(ada, 'panel F.').getByRole('button', { name: 'Add reaction' }).click();
    await ada.getByRole('menuitem', { name: '🎉' }).click();
    await expect(message(page, 'panel F.').getByRole('button', { name: '🎉 1' })).toBeVisible();
    await message(page, 'panel F.').getByRole('button', { name: '🎉 1' }).click();
    await expect(message(ada, 'panel F.').getByRole('button', { name: '🎉 2' })).toBeVisible();
    await message(page, 'panel F.').getByRole('button', { name: '🎉 2' }).click();
    await expect(message(ada, 'panel F.').getByRole('button', { name: '🎉 1' })).toBeVisible();

    await message(ada, 'panel F.').getByRole('button', { name: 'Message actions' }).click();
    await expect(ada.getByRole('menuitem', { name: 'Edit' })).toHaveCount(0);
    await ada.getByRole('menuitem', { name: 'Delete' }).click();
    await ada.getByRole('alertdialog').getByRole('button', { name: 'Delete' }).click();
    for (const tab of [ada, page]) {
        await expect(message(tab, 'panel F.')).toHaveCount(0);
    }

    await page.reload();
    await expect(message(page, 'panel F.')).toHaveCount(0);
});

async function openAs(browser: Browser, email: string, path: string): Promise<Page> {
    const context = await browser.newContext({ baseURL: test.info().project.use.baseURL });
    others.push(context);
    const page = await context.newPage();
    await signIn(page, email);
    await page.goto(path);
    return page;
}

function message(page: Page, text: string) {
    return page.getByRole('article').filter({ hasText: text });
}
