import { channelPath, createUser, createWorkspace, expect, postMessage, signIn, test } from './fixtures';

// A 2×2 red PNG, so the thumbnail job has a real image to resize.
const PNG = Buffer.from(
    'iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAIAAAD91JpzAAAAFklEQVR4nGP8z8DAwMDAxMDAwMDAAAANHQEDasKb6QAAAABJRU5ErkJggg==',
    'base64',
);

test.beforeEach(async ({ page, request }) => {
    await createUser(request, { name: 'Ada Lovelace', email: 'ada@example.com' });
    const workspace = await createWorkspace(request, { name: 'Analytical Engine', owner: 'ada@example.com' });
    await signIn(page, 'ada@example.com');
    await page.goto(channelPath(workspace, 'general'));
});

test('a member posts a message that stays in the channel', async ({ page }) => {
    await expect(page.getByRole('heading', { name: 'This is the start of #general.' })).toBeVisible();

    await postMessage(page, 'The engine can compose music.');

    await expect(page.getByRole('heading', { name: 'This is the start of #general.' })).toBeHidden();
    await page.reload();
    await expect(page.getByRole('article').filter({ hasText: 'The engine can compose music.' })).toContainText(
        'Ada Lovelace',
    );
});

test('attachments upload to storage and come back as a thumbnail and a download', async ({ page }) => {
    await page.locator('input[type="file"]').setInputFiles([
        { name: 'diagram.png', mimeType: 'image/png', buffer: PNG },
        { name: 'notes.txt', mimeType: 'text/plain', buffer: Buffer.from('Note G computes Bernoulli numbers.') },
    ]);
    await expect(page.getByText('diagram.png')).toBeVisible();

    await postMessage(page, 'Diagram and notes attached.');

    const thumbnail = page.getByRole('img', { name: 'diagram.png' });
    await expect(thumbnail).toBeVisible();
    await expect.poll(() => thumbnail.evaluate((image: HTMLImageElement) => image.naturalWidth)).toBeGreaterThan(0);

    const notes = page.getByRole('link', { name: 'notes.txt' });
    await expect(notes).toBeVisible();
    const download = await page.request.get((await notes.getAttribute('href'))!);
    expect(await download.text()).toBe('Note G computes Bernoulli numbers.');
});
