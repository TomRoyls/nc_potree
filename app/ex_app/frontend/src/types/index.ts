/**
 * TypeScript type definitions for nc_potree
 */

// Conversion status types
export type ConversionStatus = 'idle' | 'converting' | 'completed' | 'failed';

// File format types
export type FileFormat = 'las' | 'laz' | 'e57' | 'potree' | 'unknown';

// Potree viewer data
export interface PotreeViewerData {
  fileId: string;
  fileName: string;
  pointCloudUrl: string;
  conversionStatus: ConversionStatus;
  progress?: number;
  error?: string;
}

// Cache entry from backend
export interface CacheEntry {
  fileId: string;
  timestamp: number;
  size: number;
  point_count: number;
  format: FileFormat;
}

// Conversion request payload
export interface ConversionRequest {
  fileId: string;
  fileName: string;
  fileFormat: FileFormat;
  userId: string;
}

// Conversion response from backend
export interface ConversionResponse {
  fileId: string;
  status: ConversionStatus;
  progress?: number;
  pointCloudUrl?: string;
  error?: string;
}

// File info from Nextcloud
export interface FileInfo {
  id: string;
  name: string;
  size: number;
  mimetype: string;
  etag: string;
  favorite: boolean;
  permissions: number;
 mtime: number;
  type: 'file' | 'folder';
}

// Cache settings from admin panel
export interface CacheSettings {
  durationDays: number;
  maxSizeGB: number;
  enabled: boolean;
}

// Nextcloud API response types
export interface NextcloudApiResponse<T = unknown> {
  ocs: {
    meta: {
      status: string;
      statuscode: number;
      message: string;
    };
    data: T;
  };
}

// App configuration from Nextcloud
export interface AppConfig {
  cacheDurationDays: number;
  maxFileSizeGB: number;
  potreeSamplingMethod: string;
  potreeEncoding: string;
}

// Error types
export interface AppError {
  code: string;
  message: string;
  details?: unknown;
}
