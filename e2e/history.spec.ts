import {
    channelPath,
    createMessages,
    createUser,
    createWorkspace,
    expect,
    postMessage,
    signIn,
    test,
} from './fixtures';
import type { Page } from '@playwright/test';

test.beforeEach(async ({ page, request }) => {
    await createUser(request, { name: 'Ada Lovelace', email: 'ada@example.com' });
    const workspace = await createWorkspace(request, { name: 'Analytical Engine', owner: 'ada@example.com' });
    const general = workspace.channels[0].id;
    await createMessages(request, { channel: general, author: 'ada@example.com', body: 'Log entry {n}', count: 40 });
    await createMessages(request, {
        channel: general,
        author: 'ada@example.com',
        body: 'Note G computes Bernoulli numbers',
        count: 1,
    });
    await createMessages(request, { channel: general, author: 'ada@example.com', body: 'Later entry {n}', count: 40 });
    await signIn(page, 'ada@example.com');
    await page.goto(channelPath(workspace, 'general'));
});

test('scrolling up loads older messages, and new ones still land once at the bottom', async ({ page }) => {
    await expect(entry(page, 'Later entry 40')).toBeVisible();
    await expect(entry(page, 'Later entry 11')).toHaveCount(1);
    await expect(entry(page, 'Later entry 10')).toHaveCount(0);

    await expect(async () => {
        await page.getByRole('article').first().scrollIntoViewIfNeeded();
        await expect(entry(page, 'Log entry 1')).toHaveCount(1, { timeout: 1000 });
    }).toPass();
    await expect(entry(page, 'Note G computes Bernoulli numbers')).toHaveCount(1);

    await postMessage(page, 'The engine weaves algebraic patterns.');
    await expect(entry(page, 'The engine weaves algebraic patterns.')).toHaveCount(1);
    await expect(entry(page, 'Later entry 40')).toHaveCount(1);
});

test('search finds a message and opens its channel at that point in history', async ({ page }) => {
    await page.keyboard.press('ControlOrMeta+k');
    await page.getByRole('combobox', { name: 'Search' }).fill('bernoulli');
    await page.getByRole('option', { name: 'Search messages for “bernoulli”' }).click();

    await expect(page).toHaveURL(/\/search\?q=bernoulli/);
    const result = page.getByRole('link', { name: /Ada Lovelace in #general/ });
    await expect(result).toHaveCount(1);
    await result.click();

    await expect(page.getByText("You're viewing older messages.")).toBeVisible();
    await expect(entry(page, 'Note G computes Bernoulli numbers')).toBeInViewport();
    await expect(entry(page, 'Later entry 2')).toHaveCount(1);
    await expect(entry(page, 'Later entry 3')).toHaveCount(0);

    await page.getByRole('link', { name: 'Jump to latest' }).click();
    await expect(entry(page, 'Later entry 40')).toBeVisible();
    await expect(page.getByText("You're viewing older messages.")).toBeHidden();
});

function entry(page: Page, text: string) {
    return page.getByRole('article').filter({ has: page.getByText(text, { exact: true }) });
}
