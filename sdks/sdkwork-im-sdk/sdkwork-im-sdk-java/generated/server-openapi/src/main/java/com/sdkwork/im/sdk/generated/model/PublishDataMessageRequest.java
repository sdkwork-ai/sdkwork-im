package com.sdkwork.im.sdk.generated.model;


public class PublishDataMessageRequest {
    private String clientMessageId;
    private String deliveryClass;
    private String protocol;
    private Integer priority;
    private String contentType;
    private String payload;
    private String ttlMs;
    private String excludeDeviceId;

    public String getClientMessageId() {
        return this.clientMessageId;
    }

    public void setClientMessageId(String clientMessageId) {
        this.clientMessageId = clientMessageId;
    }

    public String getDeliveryClass() {
        return this.deliveryClass;
    }

    public void setDeliveryClass(String deliveryClass) {
        this.deliveryClass = deliveryClass;
    }

    public String getProtocol() {
        return this.protocol;
    }

    public void setProtocol(String protocol) {
        this.protocol = protocol;
    }

    public Integer getPriority() {
        return this.priority;
    }

    public void setPriority(Integer priority) {
        this.priority = priority;
    }

    public String getContentType() {
        return this.contentType;
    }

    public void setContentType(String contentType) {
        this.contentType = contentType;
    }

    public String getPayload() {
        return this.payload;
    }

    public void setPayload(String payload) {
        this.payload = payload;
    }

    public String getTtlMs() {
        return this.ttlMs;
    }

    public void setTtlMs(String ttlMs) {
        this.ttlMs = ttlMs;
    }

    public String getExcludeDeviceId() {
        return this.excludeDeviceId;
    }

    public void setExcludeDeviceId(String excludeDeviceId) {
        this.excludeDeviceId = excludeDeviceId;
    }
}
