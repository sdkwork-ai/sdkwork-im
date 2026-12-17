import type { CloudEnvironment } from './cloud-environment';

export interface CloudApplication {
  applicationId: string;
  appKey: string;
  name: string;
  description: string;
  iconUrl?: string | null;
  appType: string;
  status: 'active' | 'disabled';
  environments: CloudEnvironment[];
  createdBy: string;
  createdAt: string;
  updatedAt: string;
  disabledAt?: string | null;
}
