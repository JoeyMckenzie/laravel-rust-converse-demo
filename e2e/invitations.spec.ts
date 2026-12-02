import { createUser, createWorkspace, expect, freshEmail, latestEmail, linkIn, signIn, test } from './fixtures';

test('an invite from the members page lets a new person sign up and land in the workspace', async ({
    browser,
    page,
    request,
}) => {
    const [grace, ada] = [freshEmail('grace'), freshEmail('ada')];
    await createUser(request, { name: 'Grace Hopper', email: grace });
    const workspace = await createWorkspace(request, { name: 'Analytical Engine', owner: grace });

    await signIn(page, grace);
    await page.goto(`/workspaces/${workspace.slug}/members`);
    await page.getByLabel('Add or invite someone by email').fill(ada);
    await page.getByRole('button', { name: 'Add member' }).click();
    await expect(page.getByText(`Invited ${ada} to Analytical Engine.`, { exact: false })).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Pending invites' })).toBeVisible();
    await expect(page.getByText(ada, { exact: true })).toBeVisible();

    const invite = await latestEmail(request, ada);
    expect(invite.subject).toBe('Grace Hopper invited you to Analytical Engine on Converse');

    // A fresh context, so the invitee is a guest in their own browser. Close it after, or its
    // tab stays in the workspace's presence channel as whoever reuses its user ID next...
    const context = await browser.newContext();
    try {
        const invitee = await context.newPage();
        await invitee.goto(linkIn(invite, '/invitations/'));
        await expect(invitee).toHaveURL('/login');
        await invitee.getByRole('link', { name: 'Create an account' }).click();
        await invitee.getByLabel('Name').fill('Ada Lovelace');
        await invitee.getByLabel('Email').fill(ada);
        await invitee.getByLabel('Password', { exact: true }).fill('correct-horse-battery');
        await invitee.getByLabel('Confirm password').fill('correct-horse-battery');
        await invitee.getByRole('button', { name: 'Create account' }).click();

        await expect(invitee.getByRole('heading', { name: 'Join Analytical Engine' })).toBeVisible();
        await invitee.getByRole('button', { name: 'Join Analytical Engine' }).click();
        await expect(invitee.getByRole('heading', { level: 1 })).toHaveText('# general');
        await expect(invitee.getByText('Welcome to Analytical Engine.')).toBeVisible();

        await page.reload();
        await expect(page.getByRole('heading', { name: 'Pending invites' })).toBeHidden();
        await expect(page.getByText('Ada Lovelace')).toBeVisible();
    } finally {
        await context.close();
    }
});
