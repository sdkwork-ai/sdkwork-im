export interface CloudEnvironment {
  environment: 'development' | 'test' | 'production';
  status: 'active' | 'disabled';
  settings: Record<string, unknown>;
  createdAt: string;
  updatedAt: string;
}
