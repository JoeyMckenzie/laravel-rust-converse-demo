import {
    channelPath,
    createUser,
    createWorkspace,
    expect,
    freshEmail,
    latestEmail,
    linkIn,
    postMessage,
    signIn,
    test,
} from './fixtures';

test('an @mention emails only the member it names, linking back to the channel', async ({ page, request }) => {
    const [ada, grace, katherine] = [freshEmail('ada'), freshEmail('grace'), freshEmail('katherine')];
    await createUser(request, { name: 'Ada Lovelace', email: ada });
    await createUser(request, { name: 'Grace Hopper', email: grace });
    await createUser(request, { name: 'Katherine Johnson', email: katherine });
    const workspace = await createWorkspace(request, {
        name: 'Analytical Engine',
        owner: grace,
        members: [ada, katherine],
        channels: ['design'],
    });

    await signIn(page, grace);
    await page.goto(channelPath(workspace, 'design'));
    await postMessage(page, '@ada can you check the loop in Note G?');

    const mention = await latestEmail(request, ada);
    expect(mention.subject).toBe('Grace Hopper mentioned you in #design');
    expect(mention.text).toContain('@ada can you check the loop in Note G?');
    expect((await request.get('/e2e/mail', { params: { to: katherine } })).status()).toBe(404);
    expect((await request.get('/e2e/mail', { params: { to: grace } })).status()).toBe(404);

    await signIn(page, ada);
    await page.goto(linkIn(mention, '/workspaces/'));
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('# design');
    await expect(page.getByText('@ada can you check the loop in Note G?')).toBeVisible();
});
