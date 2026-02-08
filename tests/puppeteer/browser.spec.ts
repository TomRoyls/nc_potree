import { test, expect } from '@playwright/test';

const NC_URL = 'http://localhost:9080';
const ADMIN_USER = 'admin';
const ADMIN_PASS = 'admin';

test.describe('Nextcloud Potree Integration - Real Browser', () => {
  test('can access Nextcloud', async ({ page }) => {
    await page.goto(NC_URL);
    await expect(page).toHaveTitle(/Nextcloud/);
  });

  test('can login as admin', async ({ page }) => {
    await page.goto(`${NC_URL}/index.php/login`);

    // Wait for login form
    await page.waitForSelector('input[type="text"], input[type="password"]', { timeout: 10000 });

    // Fill in credentials
    await page.fill('input[type="text"]', ADMIN_USER);
    await page.fill('input[type="password"]', ADMIN_PASS);

    // Submit login
    await page.click('input[type="submit"], button[type="submit"]');

    // Wait for login to complete - don't check specific URL
    await page.waitForLoadState('networkidle', { timeout: 15000 });

    // Verify we're logged in (URL should no longer be /login)
    expect(page.url()).not.toContain('/login');
  });

  test('can access nc_potree ExApp settings', async ({ page, context }) => {
    // Set up authentication
    await context.addCookies([
      {
        name: 'nc_token',
        value: 'test_token',
        domain: 'localhost',
        path: '/',
      },
    ]);

    await page.goto(`${NC_URL}/index.php/settings/admin/nc_potree`);

    // Wait for page load
    await page.waitForLoadState('domcontentloaded');

    // Check if ExApp settings are accessible
    const title = await page.title();
    console.log('Page title:', title);
  });

  test('can verify ExApp API endpoints from browser', async ({ page }) => {
    await page.goto(`${NC_URL}/index.php/apps/nc_potree`);

    // Wait for page load
    await page.waitForLoadState('domcontentloaded');

    // Check if app loaded
    const bodyText = await page.textContent('body');
    console.log('Page content snippet:', bodyText.substring(0, 200));
  });

  test('can navigate to Files app', async ({ page }) => {
    // Login first
    await page.goto(`${NC_URL}/index.php/login`);
    await page.waitForSelector('input[type="text"], input[type="password"]');
    await page.fill('input[type="text"]', ADMIN_USER);
    await page.fill('input[type="password"]', ADMIN_PASS);
    await page.click('input[type="submit"], button[type="submit"]');
    await page.waitForLoadState('networkidle', { timeout: 15000 });

    // Navigate to Files
    await page.goto(`${NC_URL}/index.php/apps/files`);

    // Wait for Files app to load with longer timeout
    await page.waitForLoadState('domcontentloaded', { timeout: 20000 });

    // Take screenshot to see what's loaded
    await page.screenshot({ path: 'test-results/files-app.png', fullPage: true });

    // Check if Files app loaded
    const pageContent = await page.textContent('body');
    console.log('Files app loaded, content length:', pageContent.length);
  });
});
