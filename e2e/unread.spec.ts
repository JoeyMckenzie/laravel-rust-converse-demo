import { channelPath, createUser, createWorkspace, expect, postMessage, signIn, test } from './fixtures';
import type { Page } from '@playwright/test';

test('messages from others badge a channel until the reader opens it', async ({ page, request }) => {
    await createUser(request, { name: 'Ada Lovelace', email: 'ada@example.com' });
    await createUser(request, { name: 'Grace Hopper', email: 'grace@example.com' });
    const workspace = await createWorkspace(request, {
        name: 'Analytical Engine',
        owner: 'ada@example.com',
        members: ['grace@example.com'],
        channels: ['random'],
    });

    await signIn(page, 'grace@example.com');
    await page.goto(channelPath(workspace, 'random'));
    await postMessage(page, 'Found a moth in the relay.');
    await postMessage(page, 'Taped it into the logbook.');
    await expect(randomLink(page)).toHaveText('# random');

    await signIn(page, 'ada@example.com');
    await page.goto(channelPath(workspace, 'general'));
    await expect(randomLink(page)).toHaveText('# random2');

    await randomLink(page).click();
    await expect(page.getByText('Taped it into the logbook.')).toBeVisible();
    await expect(randomLink(page)).toHaveText('# random');

    await page.goto(channelPath(workspace, 'general'));
    await expect(randomLink(page)).toHaveText('# random');
});

function randomLink(page: Page) {
    return page.getByRole('navigation').getByRole('link', { name: /# random/ });
}
