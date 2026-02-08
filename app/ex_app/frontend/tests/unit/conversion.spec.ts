// Store tests: conversion.ts
import { describe, it, expect, beforeEach, vi } from 'vitest';
import { setActivePinia, createStore } from 'pinia';
import { useConversionStore } from '@/stores/conversion';
import ConversionStatus from '@/types';
import { mockOcsResponse } from '../test-setup';

describe('Conversion Store', () => {
  beforeEach(() => {
    setActivePinia(null);
  });

  describe('State management', () => {
    it('should initialize with default state', () => {
      const store = useConversionStore();

      expect(store.convertingFiles).toEqual({});
      expect(store.completedFiles).toEqual({});
      expect(store.conversionProgress).toEqual({});
    });

    it('should track converting files', () => {
      const store = useConversionStore();

      store.addConvertingFile('file-123');
      expect(store.convertingFiles).toEqual({ 'file-123': 'converting' });

      store.addConvertingFile('file-456');
      expect(store.convertingFiles).toEqual({
        'file-123': 'converting',
        'file-456': 'converting',
      });
    });

    it('should move file to completed after conversion', () => {
      const store = useConversionStore();

      store.addConvertingFile('file-123');
      store.markFileCompleted('file-123');

      expect(store.convertingFiles).toEqual({});
      expect(store.completedFiles).toEqual({ 'file-123': true });
    });

    it('should remove file from converting after failure', () => {
      const store = useConversionStore();

      store.addConvertingFile('file-123');
      store.markFileFailed('file-123');

      expect(store.convertingFiles).toEqual({});
      expect(store.failedFiles).toEqual({ 'file-123': true });
    });

    it('should track conversion progress', () => {
      const store = useConversionStore();

      store.updateConversionProgress('file-123', 50);

      expect(store.conversionProgress).toEqual({ 'file-123': 50 });
    });

    it('should clear all files on reset', () => {
      const store = useConversionStore();

      store.addConvertingFile('file-123');
      store.addConvertingFile('file-456');
      store.$reset();

      expect(store.convertingFiles).toEqual({});
      expect(store.completedFiles).toEqual({});
      expect(store.conversionProgress).toEqual({});
      expect(store.failedFiles).toEqual({});
    });
  });

  describe('Selectors', () => {
    it('should get converting files count', () => {
      const store = useConversionStore();

      store.addConvertingFile('file-123');
      store.addConvertingFile('file-456');

      const count = store.convertingFilesCount;

      expect(count).toBe(2);
    });

    it('should get completed files count', () => {
      const store = useConversionStore();

      store.markFileCompleted('file-123');
      store.markFileCompleted('file-456');

      const count = store.completedFilesCount;

      expect(count).toBe(2);
    });

    it('should get failed files count', () => {
      const store = useConversionStore();

      store.markFileFailed('file-123');
      store.markFileFailed('file-456');

      const count = store.failedFilesCount;

      expect(count).toBe(2);
    });

    it('should get conversion progress for file', () => {
      const store = useConversionStore();

      store.updateConversionProgress('file-123', 75);

      const progress = store.getConversionProgress('file-123');

      expect(progress).toBe(75);
    });

    it('should check if file is converting', () => {
      const store = useConversionStore();

      store.addConvertingFile('file-123');

      const isConverting = store.isFileConverting('file-123');

      expect(isConverting).toBe(true);
    });

    it('should check if file is completed', () => {
      const store = useConversionStore();

      store.markFileCompleted('file-123');

      const isCompleted = store.isFileCompleted('file-123');

      expect(isCompleted).toBe(true);
    });
  });

  describe('Actions', () => {
    it('should add converting file', () => {
      const store = useConversionStore();

      store.addConvertingFile('file-123');

      expect(store.convertingFiles['file-123']).toBe('converting');
    });

    it('should mark file as completed', () => {
      const store = useConversionStore();

      store.markFileCompleted('file-123');

      expect(store.completedFiles['file-123']).toBe(true);
      expect(store.convertingFiles['file-123']).toBeUndefined();
    });

    it('should mark file as failed', () => {
      const store = useConversionStore();

      store.markFileFailed('file-123');

      expect(store.failedFiles['file-123']).toBe(true);
      expect(store.completedFiles['file-123']).toBeUndefined();
      expect(store.convertingFiles['file-123']).toBeUndefined();
    });

    it('should update conversion progress', () => {
      const store = useConversionStore();

      store.updateConversionProgress('file-123', 33);

      expect(store.conversionProgress['file-123']).toBe(33);
    });

    it('should reset state', () => {
      const store = useConversionStore();

      store.addConvertingFile('file-123');
      store.addConvertingFile('file-456');

      store.$reset();

      expect(store.convertingFiles).toEqual({});
      expect(store.completedFiles).toEqual({});
      expect(store.failedFiles).toEqual({});
      expect(store.conversionProgress).toEqual({});
    });
  });
});
