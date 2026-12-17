export interface CloudCreateApplicationRequest {
  appKey: string;
  name: string;
  description?: string;
  iconUrl?: string;
  appType?: string;
  settings?: Record<string, unknown>;
}
