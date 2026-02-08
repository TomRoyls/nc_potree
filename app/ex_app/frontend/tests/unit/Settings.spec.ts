// Component tests: Settings.vue
import { describe, it, expect, vi } from 'vitest';
import { mount } from '@vue/test-utils';
import Settings from '@/components/Settings.vue';

describe('Settings.vue', () => {
  describe('Component rendering', () => {
    it('should render settings form', () => {
      const wrapper = mount(Settings, {
        props: {
          modelValue: {
            cacheDurationDays: 30,
            maxFileSizeGB: 10,
            potreeSamplingMethod: 'poisson',
            potreeEncoding: 'brotli',
          },
        },
      });

      expect(wrapper.exists()).toBe(true);
    });

    it('should display current settings', () => {
      const wrapper = mount(Settings, {
        props: {
          modelValue: {
            cacheDurationDays: 30,
            maxFileSizeGB: 10,
            potreeSamplingMethod: 'poisson',
            potreeEncoding: 'brotli',
          },
        },
      });

      const cacheDurationInput = wrapper.find('[data-test="cache-duration-input"]');
      expect(cacheDurationInput.exists()).toBe(true);
      expect(cacheDurationInput.element('input').value).toBe('30');

      const maxFileSizeInput = wrapper.find('[data-test="max-file-size-input"]');
      expect(maxFileSizeInput.exists()).toBe(true);
      expect(maxFileSizeInput.element('input').value).toBe('10');

      const samplingMethodInput = wrapper.find('[data-test="sampling-method-select"]');
      expect(samplingMethodInput.exists()).toBe(true);
      expect(samplingMethodInput.element('select').value).toBe('poisson');

      const encodingInput = wrapper.find('[data-test="encoding-select"]');
      expect(encodingInput.exists()).toBe(true);
      expect(encodingInput.element('select').value).toBe('brotli');
    });

    it('should render save button', async () => {
      const wrapper = mount(Settings, {
        props: {
          modelValue: {
            cacheDurationDays: 30,
            maxFileSizeGB: 10,
            potreeSamplingMethod: 'poisson',
            potreeEncoding: 'brotli',
          },
        },
      });

      const saveButton = wrapper.find('[data-test="save-settings-button"]');
      expect(saveButton.exists()).toBe(true);
      expect(saveButton.text()).toContain('Save Settings');
    });

    it('should disable save button while saving', async () => {
      const wrapper = mount(Settings, {
        props: {
          modelValue: {
            cacheDurationDays: 30,
            maxFileSizeGB: 10,
            potreeSamplingMethod: 'poisson',
            potreeEncoding: 'brotli',
          },
          isLoading: true,
        },
      });

      await wrapper.vm.$nextTick();

      const saveButton = wrapper.find('[data-test="save-settings-button"]');
      expect(saveButton.attributes('disabled')).toBeDefined();
    });

    it('should render reset button', () => {
      const wrapper = mount(Settings, {
        props: {
          modelValue: {
            cacheDurationDays: 30,
            maxFileSizeGB: 10,
            potreeSamplingMethod: 'poisson',
            potreeEncoding: 'brotli',
          },
        },
      });

      const resetButton = wrapper.find('[data-test="reset-settings-button"]');
      expect(resetButton.exists()).toBe(true);
      expect(resetButton.text()).toContain('Reset to Defaults');
    });

    it('should render success message after save', async () => {
      const wrapper = mount(Settings, {
        props: {
          modelValue: {
            cacheDurationDays: 30,
            maxFileSizeGB: 10,
            potreeSamplingMethod: 'poisson',
            potreeEncoding: 'brotli',
          },
        },
      });

      await wrapper.vm.$nextTick();

      const successMessage = wrapper.find('[data-test="success-message"]');
      expect(successMessage.exists()).toBe(false);

      await wrapper.setData('showSuccess', true);
      await wrapper.vm.$nextTick();

      expect(successMessage.exists()).toBe(true);
      expect(successMessage.text()).toContain('Settings saved successfully');
    });
  });

  describe('Form validation', () => {
    it('should validate cache duration minimum (1 day)', async () => {
      const wrapper = mount(Settings, {
        props: {
          modelValue: {
            cacheDurationDays: 0, // Invalid: must be >= 1
          },
        },
      });

      const saveButton = wrapper.find('[data-test="save-settings-button"]');
      await saveButton.trigger('click');

      expect(wrapper.emitted('validation-error')).toBeTruthy();
    });

    it('should validate max file size range (1-100 GB)', async () => {
      const wrapper = mount(Settings, {
        props: {
          modelValue: {
            maxFileSizeGB: 150, // Invalid: must be 1-100
          },
        },
      });

      const saveButton = wrapper.find('[data-test="save-settings-button"]');
      await saveButton.trigger('click');

      expect(wrapper.emitted('validation-error')).toBeTruthy();
    });

    it('should validate sampling method options', async () => {
      const wrapper = mount(Settings, {
        props: {
          modelValue: {
            potreeSamplingMethod: 'invalid_method',
          },
        },
      });

      const saveButton = wrapper.find('[data-test="save-settings-button"]');
      await saveButton.trigger('click');

      expect(wrapper.emitted('validation-error')).toBeTruthy();
    });

    it('should validate encoding options', async () => {
      const wrapper = mount(Settings, {
        props: {
          modelValue: {
            potreeEncoding: 'invalid_encoding',
          },
        },
      });

      const saveButton = wrapper.find('[data-test="save-settings-button"]');
      await saveButton.trigger('click');

      expect(wrapper.emitted('validation-error')).toBeTruthy();
    });
  });

  describe('Reset functionality', () => {
    it('should reset to default values', async () => {
      const wrapper = mount(Settings, {
        props: {
          modelValue: {
            cacheDurationDays: 30,
            maxFileSizeGB: 10,
            potreeSamplingMethod: 'poisson',
            potreeEncoding: 'brotli',
          },
        },
      });

      const resetButton = wrapper.find('[data-test="reset-settings-button"]');
      await resetButton.trigger('click');

      expect(wrapper.emitted('reset-settings')).toBeTruthy();

      const cacheDurationInput = wrapper.find('[data-test="cache-duration-input"]');
      expect(cacheDurationInput.element('input').value).toBe('30');

      const maxFileSizeInput = wrapper.find('[data-test="max-file-size-input"]');
      expect(maxFileSizeInput.element('input').value).toBe('10');

      const samplingMethodInput = wrapper.find('[data-test="sampling-method-select"]');
      expect(samplingMethodInput.element('select').value).toBe('poisson');

      const encodingInput = wrapper.find('[data-test="encoding-select"]');
      expect(encodingInput.element('select').value).toBe('brotli');
    });

    it('should emit reset event with default values', async () => {
      const wrapper = mount(Settings, {
        props: {
          modelValue: {
            cacheDurationDays: 30,
            maxFileSizeGB: 10,
            potreeSamplingMethod: 'poisson',
            potreeEncoding: 'brotli',
          },
        },
      });

      const resetButton = wrapper.find('[data-test="reset-settings-button"]');
      await resetButton.trigger('click');

      const emittedEvents = wrapper.emitted('reset-settings');
      expect(emittedEvents).toBeTruthy();

      expect(emittedEvents[0].args[0]).toEqual({
        cacheDurationDays: 30,
        maxFileSizeGB: 10,
        potreeSamplingMethod: 'poisson',
        potreeEncoding: 'brotli',
      });
    });
  });

  describe('User interactions', () => {
    it('should update cache duration on input change', async () => {
      const wrapper = mount(Settings, {
        props: {
          modelValue: {
            cacheDurationDays: 30,
            maxFileSizeGB: 10,
            potreeSamplingMethod: 'poisson',
            potreeEncoding: 'brotli',
          },
        },
      });

      const cacheDurationInput = wrapper.find('[data-test="cache-duration-input"]');
      await cacheDurationInput.setValue(60);
      await wrapper.vm.$nextTick();

      expect(wrapper.emitted('update:modelValue')).toBeTruthy();
      expect(wrapper.emitted('update:modelValue')[0].args[0]).toEqual({
        cacheDurationDays: 60,
      });
    });

    it('should update max file size on input change', async () => {
      const wrapper = mount(Settings, {
        props: {
          modelValue: {
            cacheDurationDays: 30,
            maxFileSizeGB: 10,
            potreeSamplingMethod: 'poisson',
            potreeEncoding: 'brotli',
          },
        },
      });

      const maxFileSizeInput = wrapper.find('[data-test="max-file-size-input"]');
      await maxFileSizeInput.setValue(20);
      await wrapper.vm.$nextTick();

      expect(wrapper.emitted('update:modelValue')).toBeTruthy();
      expect(wrapper.emitted('update:modelValue')[0].args[0]).toEqual({
        maxFileSizeGB: 20,
      });
    });

    it('should update sampling method on select change', async () => {
      const wrapper = mount(Settings, {
        props: {
          modelValue: {
            cacheDurationDays: 30,
            maxFileSizeGB: 10,
            potreeSamplingMethod: 'poisson',
            potreeEncoding: 'brotli',
          },
        },
      });

      const samplingMethodSelect = wrapper.find('[data-test="sampling-method-select"]');
      await samplingMethodSelect.setValue('random');
      await wrapper.vm.$nextTick();

      expect(wrapper.emitted('update:modelValue')).toBeTruthy();
      expect(wrapper.emitted('update:modelValue')[0].args[0]).toEqual({
        potreeSamplingMethod: 'random',
      });
    });

    it('should update encoding on select change', async () => {
      const wrapper = mount(Settings, {
        props: {
          modelValue: {
            cacheDurationDays: 30,
            maxFileSizeGB: 10,
            potreeSamplingMethod: 'poisson',
            potreeEncoding: 'brotli',
          },
        },
      });

      const encodingSelect = wrapper.find('[data-test="encoding-select"]');
      await encodingSelect.setValue('gzip');
      await wrapper.vm.$nextTick();

      expect(wrapper.emitted('update:modelValue')).toBeTruthy();
      expect(wrapper.emitted('update:modelValue')[0].args[0]).toEqual({
        potreeEncoding: 'gzip',
      });
    });
  });
});
