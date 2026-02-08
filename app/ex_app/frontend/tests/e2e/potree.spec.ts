// Playwright E2E tests
import { test, expect, Page, BrowserContext } from '@playwright/test';
import { setup: setupTest } from '../tests/test-setup';

test.describe('Potree ExApp - Admin Settings', () => {
  test.beforeEach(async ({ page }) => {
    // Navigate to admin settings
    await page.goto('/settings/admin/nc_potree');

    // Wait for settings page to load
    await page.waitForSelector('[data-test="settings-page"]', { state: 'visible' });
  });

  test('should load and display current settings', async ({ page }) => {
    // Get initial values
    const cacheDuration = await page.inputValue('[data-test="cache-duration-input"]');
    const maxFileSize = await page.inputValue('[data-test="max-file-size-input"]');
    const samplingMethod = await page.inputValue('[data-test="sampling-method-select"]');
    const encoding = await page.inputValue('[data-test="encoding-select"]');

    // Verify defaults
    expect(cacheDuration).toBe('30');
    expect(maxFileSize).toBe('10');
    expect(samplingMethod).toBe('poisson');
    expect(encoding).toBe('brotli');
  });

  test('should update cache duration', async ({ page }) => {
    await page.fill('[data-test="cache-duration-input"]', '60');
    await page.click('[data-test="save-settings-button"]');

    // Wait for save
    await page.waitForSelector('[data-test="success-message"]', { state: 'visible', timeout: 5000 });

    // Verify update
    const cacheDuration = await page.inputValue('[data-test="cache-duration-input"]');
    expect(cacheDuration).toBe('60');
  });

  test('should validate cache duration minimum (1 day)', async ({ page }) => {
    await page.fill('[data-test="cache-duration-input"]', '0');
    await page.click('[data-test="save-settings-button"]');

    // Wait for validation error
    await page.waitForSelector('[data-test="validation-error"]', { state: 'visible', timeout: 5000 });

    // Verify input still has invalid value
    const cacheDuration = await page.inputValue('[data-test="cache-duration-input"]');
    expect(cacheDuration).toBe('0');
  });

  test('should validate max file size range (1-100 GB)', async ({ page }) => {
    await page.fill('[data-test="max-file-size-input"]', '150');
    await page.click('[data-test="save-settings-button"]');

    // Wait for validation error
    await page.waitForSelector('[data-test="validation-error"]', { state: 'visible', timeout: 5000 });

    // Verify input still has invalid value
    const maxFileSize = await page.inputValue('[data-test="max-file-size-input"]');
    expect(maxFileSize).toBe('150');
  });

  test('should update max file size', async ({ page }) => {
    await page.fill('[data-test="max-file-size-input"]', '20');
    await page.click('[data-test="save-settings-button"]');

    // Wait for success message
    await page.waitForSelector('[data-test="success-message"]', { state: 'visible', timeout: 5000 });

    const maxFileSize = await page.inputValue('[data-test="max-file-size-input"]');
    expect(maxFileSize).toBe('20');
  });

  test('should reset to defaults', async ({ page }) => {
    await page.click('[data-test="reset-settings-button"]');

    // Wait for success message
    await page.waitForSelector('[data-test="success-message"]', { state: 'visible', timeout: 5000 });

    // Verify reset to defaults
    const cacheDuration = await page.inputValue('[data-test="cache-duration-input"]');
    expect(cacheDuration).toBe('30');
    expect(await page.inputValue('[data-test="max-file-size-input"]')).toBe('10');
    expect(await page.inputValue('[data-test="sampling-method-select"]')).toBe('poisson');
    expect(await page.inputValue('[data-test="encoding-select"]')).toBe('brotli');
  });

  test('should persist settings to localStorage', async ({ page, context }) => {
    // Mock localStorage
    const localStorageData: {};
    await context.addInitScript(() => {
      Object.defineProperty(window, 'localStorage', {
        value: localStorageData,
        configurable: true,
      });
    });

    // Update settings
    await page.fill('[data-test="cache-duration-input"]', '45');
    await page.fill('[data-test="max-file-size-input"]', '15');
    await page.fill('[data-test="sampling-method-select"]', 'random');
    await page.fill('[data-test="encoding-select"]', 'gzip');
    await page.click('[data-test="save-settings-button"]');

    await page.waitForTimeout(2000);

    // Verify localStorage was updated
    const storedData = JSON.parse(localStorage.getItem('nc_potree-settings') || '{}');
    expect(storedData).toEqual({
      cacheDurationDays: 45,
      maxFileSizeGB: 15,
      potreeSamplingMethod: 'random',
      potreeEncoding: 'gzip',
    });
  });

  test.describe('Potree ExApp - File Conversion Flow', () => {
    test.beforeEach(async ({ page }) => {
      // Navigate to files page
      await page.goto('/apps/files');

      // Create a test file
      await page.evaluate(() => {
        const formData = new FormData();
        formData.append('file', new Blob(['test point cloud data'], { type: 'application/octet-stream' }));
        formData.append('filename', 'pointcloud.las');

        fetch('http://localhost:8080/remote.php/dav/files/pointcloud.las', {
          method: 'POST',
          body: formData,
          headers: {
            'OCS-APIREQUEST': 'true',
          'Authorization': 'Basic ' + btoa('admin:admin'),
          },
        });
      });

      await page.waitForTimeout(2000);
    });

  test('should trigger conversion and show progress', async ({ page }) => {
    // Navigate to files page
    await page.goto('/apps/files');

    // Open file actions menu
    await page.click('[data-test="view-in-3d-button"][data-file-id="test-file-123"]');

    // Wait for conversion to start
    await page.waitForSelector('[data-test="progress-bar"]', { state: 'visible', timeout: 10000 });

    // Verify progress
    const progressBar = await page.$('[data-test="progress-bar"]');
    const progress = await progressBar.getAttribute('value');

    expect(progress).toBeGreaterThanOrEqual(0);
    expect(progress).toBeLessThanOrEqual(100);
  });

  test('should show viewer when conversion completes', async ({ page }) => {
    // Navigate to files page
    await page.goto('/apps/files');

    // Wait for conversion to complete
    await page.waitForTimeout(5000);

    // Check if viewer button appeared
    const viewerButton = await page.$('[data-test="view-in-3d-button"][data-file-id="test-file-123"]');

    if (await viewerButton.isVisible()) {
      await viewerButton.click();

      // Wait for Potree viewer to load
      await page.waitForSelector('[data-test="potree-viewer"]', { state: 'visible', timeout: 10000 });

      // Verify viewer URL is correct
      const viewerContainer = await page.$('[data-test="potree-viewer"]');
      const viewerSrc = await viewerContainer.getAttribute('src');

      expect(viewerSrc).toContain('/api/viewer/test-file-123');
    }
  });

  test.describe('Potree ExApp - File Deletion and Cache Cleanup', () => {
    test.beforeEach(async ({ page }) => {
      // Navigate to files page
      await page.goto('/apps/files');
    });

  test('should delete file and clear cache', async ({ page }) => {
    // Select file
    await page.click('[data-test="view-in-3d-button"][data-file-id="test-file-123"]');

    // Wait for context menu
    await page.waitForSelector('[data-test="context-menu"]', { state: 'visible', timeout: 5000 });

    // Click delete action
    await page.click('[data-test="context-menu-delete-action"][data-file-id="test-file-123"]');

    // Wait for deletion
    await page.waitForTimeout(2000);

    // Verify file is deleted
    const deletedFile = await page.$('[data-test="file-list-item"][data-file-id="test-file-123"]');

    expect(deletedFile).not.toBeVisible();
  });

  test('should cleanup expired caches', async ({ page }) => {
    // Navigate to admin settings
    await page.goto('/settings/admin/nc_potree');

    // Wait for admin panel
    await page.waitForSelector('[data-test="settings-page"]', { state: 'visible', timeout: 5000 });

    // Click cleanup button
    await page.click('[data-test="clear-cache-button"]');

    // Wait for success message
    await page.waitForSelector('[data-test="success-message"]', { state: 'visible', timeout: 5000 });

    // Verify success
    const successMessage = await page.$('[data-test="success-message"]');
    expect(successMessage.textContent()).toContain('Cache cleared successfully');
  });

  test.describe('Potree ExApp - Potree Viewer Loading', () => {
    test.beforeEach(async ({ page }) => {
      // Setup: Create a file that will be converted
      await page.evaluate(() => {
        localStorage.setItem('nc_potree-test-file-id', 'test-file-456');
        localStorage.setItem('nc_potree-test-file-status', 'converting');
        localStorage.setItem('nc_potree-test-file-size', '2097152');
      });

      // Navigate to files page
      await page.goto('/apps/files');

      await page.waitForTimeout(2000);
    });

  test('should display loading state', async ({ page }) => {
    const loadingElement = await page.$('[data-test="loading-state"]');

    expect(loadingElement.exists()).toBe(true);
    expect(loadingElement.textContent()).toContain('Converting point cloud...');
  });

  test('should complete conversion and hide loading', async ({ page }) => {
    // Set file status to completed
    await page.evaluate(() => {
      localStorage.setItem('nc_potree-test-file-status', 'completed');
    });

    // Wait for completion
    await page.waitForTimeout(5000);

    const loadingElement = await page.$('[data-test="loading-state"]');

    expect(loadingElement.exists()).toBe(false);
  });

  test('should handle conversion failure', async ({ page }) => {
    // Setup: Create a file with error
    await page.evaluate(() => {
      localStorage.setItem('nc_potree-test-file-id', 'test-file-457');
      localStorage.setItem('nc_potree-test-file-status', 'failed');
    });

    // Navigate to files page
    await page.goto('/apps/files');

    await page.waitForTimeout(2000);

    // Check for error message
    const errorElement = await page.$('[data-test="error-state"]');

    if (await errorElement.isVisible()) {
      expect(errorElement.textContent()).toContain('Conversion failed');
    }
  });

  test.describe('Potree ExApp - Responsive Design', () => {
    test.beforeEach(async ({ page, context }) => {
      // Set mobile viewport
      await context.setViewportSize({ width: 375, height: 667 });

      await page.goto('/apps/files');
      await page.waitForTimeout(2000);
    });

  test('should be responsive on mobile', async ({ page, context }) => {
      const container = await page.$('[data-test="viewer-container"]');

      const classes = await container.getAttribute('class');

      expect(classes).toContain('mobile');
    });

  test('should be responsive on desktop', async ({ page, context }) => {
      // Set desktop viewport
      await context.setViewportSize({ width: 1920, height: 1080 });

      await page.goto('/apps/files');
      await page.waitForTimeout(2000);

      const container = await page.$('[data-test="viewer-container"]');

      const classes = await container.getAttribute('class');

      expect(classes).not.toContain('mobile');
    });

  test.describe('Potree ExApp - Error Handling', () => {
    test.beforeEach(async ({ page }) => {
      // Navigate to invalid URL
      await page.goto('/invalid-page-404');
    });

    test('should handle 404 errors gracefully', async ({ page }) => {
      // Check for error message
      const errorElement = await page.$('[data-test="error-message"]');

      if (await errorElement.isVisible()) {
        expect(errorElement.textContent()).toContain('Page not found');
      }
    });

  test.describe('Potree ExApp - Cross-Browser Testing', () => {
    test.use('chromium');
  });
