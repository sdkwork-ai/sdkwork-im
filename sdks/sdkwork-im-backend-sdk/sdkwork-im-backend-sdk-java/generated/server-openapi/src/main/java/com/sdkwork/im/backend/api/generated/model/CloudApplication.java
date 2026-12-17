package com.sdkwork.im.backend.api.generated.model;

import java.util.List;

public class CloudApplication {
    private String applicationId;
    private String appKey;
    private String name;
    private String description;
    private String iconUrl;
    private String appType;
    private String status;
    private List<CloudEnvironment> environments;
    private String createdBy;
    private String createdAt;
    private String updatedAt;
    private String disabledAt;

    public String getApplicationId() {
        return this.applicationId;
    }

    public void setApplicationId(String applicationId) {
        this.applicationId = applicationId;
    }

    public String getAppKey() {
        return this.appKey;
    }

    public void setAppKey(String appKey) {
        this.appKey = appKey;
    }

    public String getName() {
        return this.name;
    }

    public void setName(String name) {
        this.name = name;
    }

    public String getDescription() {
        return this.description;
    }

    public void setDescription(String description) {
        this.description = description;
    }

    public String getIconUrl() {
        return this.iconUrl;
    }

    public void setIconUrl(String iconUrl) {
        this.iconUrl = iconUrl;
    }

    public String getAppType() {
        return this.appType;
    }

    public void setAppType(String appType) {
        this.appType = appType;
    }

    public String getStatus() {
        return this.status;
    }

    public void setStatus(String status) {
        this.status = status;
    }

    public List<CloudEnvironment> getEnvironments() {
        return this.environments;
    }

    public void setEnvironments(List<CloudEnvironment> environments) {
        this.environments = environments;
    }

    public String getCreatedBy() {
        return this.createdBy;
    }

    public void setCreatedBy(String createdBy) {
        this.createdBy = createdBy;
    }

    public String getCreatedAt() {
        return this.createdAt;
    }

    public void setCreatedAt(String createdAt) {
        this.createdAt = createdAt;
    }

    public String getUpdatedAt() {
        return this.updatedAt;
    }

    public void setUpdatedAt(String updatedAt) {
        this.updatedAt = updatedAt;
    }

    public String getDisabledAt() {
        return this.disabledAt;
    }

    public void setDisabledAt(String disabledAt) {
        this.disabledAt = disabledAt;
    }
}
