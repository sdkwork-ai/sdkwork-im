package com.sdkwork.im.sdk.generated.model;

import java.util.List;
import java.util.Map;

public class UpdateDataChannelRequest {
    private String name;
    private String deliveryClass;
    private List<String> allowedProtocols;
    private String ttlMs;
    private Integer maxRetainedMessages;
    private Map<String, String> metadata;

    public String getName() {
        return this.name;
    }

    public void setName(String name) {
        this.name = name;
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

    public Map<String, String> getMetadata() {
        return this.metadata;
    }

    public void setMetadata(Map<String, String> metadata) {
        this.metadata = metadata;
    }
}
