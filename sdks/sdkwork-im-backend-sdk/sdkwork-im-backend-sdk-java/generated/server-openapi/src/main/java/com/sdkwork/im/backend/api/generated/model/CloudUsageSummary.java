package com.sdkwork.im.backend.api.generated.model;

import java.util.List;

public class CloudUsageSummary {
    private String period;
    private List<CloudUsageMetric> metrics;

    public String getPeriod() {
        return this.period;
    }

    public void setPeriod(String period) {
        this.period = period;
    }

    public List<CloudUsageMetric> getMetrics() {
        return this.metrics;
    }

    public void setMetrics(List<CloudUsageMetric> metrics) {
        this.metrics = metrics;
    }
}
