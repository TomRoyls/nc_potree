// Component tests: PotreeViewer.vue
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { mount } from '@vue/test-utils';
import PotreeViewer from '@/components/PotreeViewer.vue';
import { mockOcsResponse } from '../test-setup';

describe('PotreeViewer.vue', () => {
  let wrapper: any;

  beforeEach(() => {
    wrapper = null;
  });

  afterEach(() => {
    if (wrapper) {
      wrapper.unmount();
    }
  });

  describe('Component rendering', () => {
    it('should render component', () => {
      wrapper = mount(PotreeViewer, {
        props: {
          fileId: 'test-file-123',
          fileUrl: '/files/user/test.las',
          conversionStatus: 'completed',
        },
      });

      expect(wrapper.exists()).toBe(true);
    });

    it('should render loading state', async () => {
      wrapper = mount(PotreeViewer, {
        props: {
          fileId: 'test-file-123',
          fileUrl: '/files/user/test.las',
          conversionStatus: 'converting',
        },
      });

      await wrapper.vm.$nextTick();

      const loadingElement = wrapper.find('[data-test="loading-state"]');
      expect(loadingElement.exists()).toBe(true);
      expect(loadingElement.text()).toContain('Converting point cloud...');
    });

    it('should render error state', async () => {
      wrapper = mount(PotreeViewer, {
        props: {
          fileId: 'test-file-123',
          fileUrl: '/files/user/test.las',
          conversionStatus: 'failed',
          errorMessage: 'Conversion failed',
        },
      });

      await wrapper.vm.$nextTick();

      const errorElement = wrapper.find('[data-test="error-state"]');
      expect(errorElement.exists()).toBe(true);
      expect(errorElement.text()).toContain('Conversion failed');
    });

    it('should render Potree viewer when conversion completes', async () => {
      wrapper = mount(PotreeViewer, {
        props: {
          fileId: 'test-file-123',
          fileUrl: '/files/user/test.las',
          conversionStatus: 'completed',
          viewerUrl: '/api/viewer/test-file-123',
        },
      });

      await wrapper.vm.$nextTick();

      const viewerElement = wrapper.find('[data-test="potree-viewer"]');
      expect(viewerElement.exists()).toBe(true);
      expect(viewerElement.attributes('src')).toContain('/api/viewer/test-file-123');
    });

    it('should handle missing viewer URL gracefully', async () => {
      wrapper = mount(PotreeViewer, {
        props: {
          fileId: 'test-file-123',
          fileUrl: '/files/user/test.las',
          conversionStatus: 'completed',
          viewerUrl: null,
        },
      });

      await wrapper.vm.$nextTick();

      const warningElement = wrapper.find('[data-test="warning-message"]');
      expect(warningElement.exists()).toBe(true);
      expect(warningElement.text()).toContain('Viewer URL not available');
    });
  });

  describe('User interactions', () => {
    it('should emit view-in-3d action', async () => {
      wrapper = mount(PotreeViewer, {
        props: {
          fileId: 'test-file-123',
          fileUrl: '/files/user/test.las',
          conversionStatus: 'completed',
          viewerUrl: '/api/viewer/test-file-123',
        },
      });

      await wrapper.vm.$nextTick();

      const button = wrapper.find('[data-test="view-in-3d-button"]');
      await button.trigger('click');

      expect(wrapper.emitted('view-in-3d')).toBeTruthy();
    });

    it('should show loading indicator during conversion', async () => {
      wrapper = mount(PotreeViewer, {
        props: {
          fileId: 'test-file-123',
          fileUrl: '/files/user/test.las',
          conversionStatus: 'converting',
        },
      });

      await wrapper.vm.$nextTick();

      const progressBar = wrapper.find('[data-test="progress-bar"]');
      expect(progressBar.exists()).toBe(true);
      expect(progressBar.attributes('value')).toContain('0');
    });

    it('should hide loading indicator after conversion completes', async () => {
      wrapper = mount(PotreeViewer, {
        props: {
          fileId: 'test-file-123',
          fileUrl: '/files/user/test.las',
          conversionStatus: 'completed',
          viewerUrl: '/api/viewer/test-file-123',
        },
      });

      await wrapper.vm.$nextTick();
      await wrapper.vm.$nextTick();

      const loadingElement = wrapper.find('[data-test="loading-state"]');
      expect(loadingElement.exists()).toBe(false);
    });
  });

  describe('File format support', () => {
    it('should support LAS format', () => {
      wrapper = mount(PotreeViewer, {
        props: {
          fileId: 'test-file-123',
          fileUrl: '/files/user/test.las',
          fileFormat: 'las',
        },
      });

      const formatBadge = wrapper.find('[data-test="format-badge"]');
      expect(formatBadge.exists()).toBe(true);
      expect(formatBadge.text()).toContain('LAS');
    });

    it('should support LAZ format', () => {
      wrapper = mount(PotreeViewer, {
        props: {
          fileId: 'test-file-123',
          fileUrl: '/files/user/test.laz',
          fileFormat: 'laz',
        },
      });

      const formatBadge = wrapper.find('[data-test="format-badge"]');
      expect(formatBadge.exists()).toBe(true);
      expect(formatBadge.text()).toContain('LAZ');
    });

    it('should support E57 format', () => {
      wrapper = mount(PotreeViewer, {
        props: {
          fileId: 'test-file-123',
          fileUrl: '/files/user/test.e57',
          fileFormat: 'e57',
        },
      });

      const formatBadge = wrapper.find('[data-test="format-badge"]');
      expect(formatBadge.exists()).toBe(true);
      expect(formatBadge.text()).toContain('E57');
    });
  });

  describe('Metadata display', () => {
    it('should display file size', async () => {
      wrapper = mount(PotreeViewer, {
        props: {
          fileId: 'test-file-123',
          fileSize: 1048576, // 1MB
        },
      });

      await wrapper.vm.$nextTick();

      const sizeElement = wrapper.find('[data-test="file-size"]');
      expect(sizeElement.exists()).toBe(true);
      expect(sizeElement.text()).toContain('1 MB');
    });

    it('should display point count', async () => {
      wrapper = mount(PotreeViewer, {
        props: {
          fileId: 'test-file-123',
          pointCount: 1000000,
        },
      });

      await wrapper.vm.$nextTick();

      const pointCountElement = wrapper.find('[data-test="point-count"]');
      expect(pointCountElement.exists()).toBe(true);
      expect(pointCountElement.text()).toContain('1,000,000');
    });

    it('should display conversion date', async () => {
      const date = new Date('2025-02-06T20:00:00Z');
      wrapper = mount(PotreeViewer, {
        props: {
          fileId: 'test-file-123',
          conversionDate: date.toISOString(),
        },
      });

      await wrapper.vm.$nextTick();

      const dateElement = wrapper.find('[data-test="conversion-date"]');
      expect(dateElement.exists()).toBe(true);
      expect(dateElement.text()).toContain('Feb 6, 2025');
    });
  });

  describe('Responsive design', () => {
    it('should be responsive on mobile', async () => {
      Object.defineProperty(window, 'innerWidth', {
        writable: true,
        configurable: true,
        value: 375, // Mobile width
      });

      wrapper = mount(PotreeViewer, {
        props: {
          fileId: 'test-file-123',
          viewerUrl: '/api/viewer/test-file-123',
        },
      });

      await wrapper.vm.$nextTick();

      const container = wrapper.find('[data-test="viewer-container"]');
      expect(container.classes()).toContain('mobile');
    });

    it('should be responsive on desktop', async () => {
      Object.defineProperty(window, 'innerWidth', {
        writable: true,
        configurable: true,
        value: 1920, // Desktop width
      });

      wrapper = mount(PotreeViewer, {
        props: {
          fileId: 'test-file-123',
          viewerUrl: '/api/viewer/test-file-123',
        },
      });

      await wrapper.vm.$nextTick();

      const container = wrapper.find('[data-test="viewer-container"]');
      expect(container.classes()).not.toContain('mobile');
    });
  });
});
