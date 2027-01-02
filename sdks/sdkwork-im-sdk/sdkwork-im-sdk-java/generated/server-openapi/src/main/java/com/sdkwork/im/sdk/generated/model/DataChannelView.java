package com.sdkwork.im.sdk.generated.model;

import java.util.List;
import java.util.Map;

public class DataChannelView {
    private String channelId;
    private String tenantId;
    private String organizationId;
    private String name;
    private String mode;
    private String deliveryClass;
    private List<String> allowedProtocols;
    private Integer maxMembers;
    private String maxPayloadBytes;
    private String ttlMs;
    private Integer maxRetainedMessages;
    private String createdBy;
    private String createdAtMs;
    private String updatedAtMs;
    private Map<String, String> metadata;

    public String getChannelId() {
        return this.channelId;
    }

    public void setChannelId(String channelId) {
        this.channelId = channelId;
    }

    public String getTenantId() {
        return this.tenantId;
    }

    public void setTenantId(String tenantId) {
        this.tenantId = tenantId;
    }

    public String getOrganizationId() {
        return this.organizationId;
    }

    public void setOrganizationId(String organizationId) {
        this.organizationId = organizationId;
    }

    public String getName() {
        return this.name;
    }

    public void setName(String name) {
        this.name = name;
    }

    public String getMode() {
        return this.mode;
    }

    public void setMode(String mode) {
        this.mode = mode;
    }

    public String getDeliveryClass() {
        return this.deliveryClass;
    }

    public void setDeliveryClass(String deliveryClass) {
        this.deliveryClass = deliveryClass;
    }

    public List<String> getAllowedProtocols() {
        return this.allowedProtocols;
    }

    public void setAllowedProtocols(List<String> allowedProtocols) {
        this.allowedProtocols = allowedProtocols;
    }

    public Integer getMaxMembers() {
        return this.maxMembers;
    }

    public void setMaxMembers(Integer maxMembers) {
        this.maxMembers = maxMembers;
    }

    public String getMaxPayloadBytes() {
        return this.maxPayloadBytes;
    }

    public void setMaxPayloadBytes(String maxPayloadBytes) {
        this.maxPayloadBytes = maxPayloadBytes;
    }

    public String getTtlMs() {
        return this.ttlMs;
    }

    public void setTtlMs(String ttlMs) {
        this.ttlMs = ttlMs;
    }

    public Integer getMaxRetainedMessages() {
        return this.maxRetainedMessages;
    }

    public void setMaxRetainedMessages(Integer maxRetainedMessages) {
        this.maxRetainedMessages = maxRetainedMessages;
    }

    public String getCreatedBy() {
        return this.createdBy;
    }

    public void setCreatedBy(String createdBy) {
        this.createdBy = createdBy;
    }

    public String getCreatedAtMs() {
        return this.createdAtMs;
    }

    public void setCreatedAtMs(String createdAtMs) {
        this.createdAtMs = createdAtMs;
    }

    public String getUpdatedAtMs() {
        return this.updatedAtMs;
    }

    public void setUpdatedAtMs(String updatedAtMs) {
        this.updatedAtMs = updatedAtMs;
    }

    public Map<String, String> getMetadata() {
        return this.metadata;
    }

    public void setMetadata(Map<String, String> metadata) {
        this.metadata = metadata;
    }
}
