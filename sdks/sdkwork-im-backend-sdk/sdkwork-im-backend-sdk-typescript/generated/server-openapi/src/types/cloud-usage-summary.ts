import type { CloudUsageMetric } from './cloud-usage-metric';

export interface CloudUsageSummary {
  period: string;
  metrics: CloudUsageMetric[];
}
