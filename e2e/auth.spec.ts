import { expect, freshEmail, latestEmail, linkIn, seed, test } from './fixtures';

test('a new account verifies its email from the link Mailpit caught', async ({ page, request }) => {
    const email = freshEmail('taylor');

    await page.goto('/register');
    await page.getByLabel('Name').fill('Taylor Otwell');
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password', { exact: true }).fill('correct-horse-battery');
    await page.getByLabel('Confirm password').fill('correct-horse-battery');
    await page.getByRole('button', { name: 'Create account' }).click();

    await expect(page).toHaveURL('/verify-email');
    await expect(page.getByText(`We sent a verification link to ${email}.`)).toBeVisible();

    const verification = await latestEmail(request, email);
    expect(verification.subject).toBe('Verify your email address');
    await page.goto(linkIn(verification, '/verify-email/'));

    await expect(page).toHaveURL('/dashboard');
    await expect(page.getByRole('heading', { name: "You're not in any workspaces yet." })).toBeVisible();
});

test('the demo account logs in to the seeded workspace with unread channels', async ({ page, request }) => {
    await seed(request, 'database');

    await page.goto('/login');
    await page.getByLabel('Email').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();

    await expect(page).toHaveURL('/dashboard');
    await page.getByRole('link', { name: 'Converse Demo' }).click();

    const sidebar = page.getByRole('navigation');
    await expect(sidebar.getByRole('link', { name: /# engineering/ })).toHaveText(/^# engineering\d+$/);
    await expect(sidebar.getByRole('link', { name: /# random/ })).toHaveText(/^# random\d+$/);
    await expect(sidebar.getByRole('link', { name: /# design/ })).toHaveText('# design');
});
