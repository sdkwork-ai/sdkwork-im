export interface CloudUpdateApplicationRequest {
  name?: string;
  description?: string;
  iconUrl?: string;
  appType?: string;
  status?: 'active' | 'disabled';
  settings?: Record<string, unknown>;
}
