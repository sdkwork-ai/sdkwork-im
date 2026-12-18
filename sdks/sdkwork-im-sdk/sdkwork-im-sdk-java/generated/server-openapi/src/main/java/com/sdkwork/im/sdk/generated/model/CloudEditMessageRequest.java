package com.sdkwork.im.sdk.generated.model;

import java.util.Map;

public class CloudEditMessageRequest {
    private String messageType;
    private Map<String, Object> payload;

    public String getMessageType() {
        return this.messageType;
    }

    public void setMessageType(String messageType) {
        this.messageType = messageType;
    }

    public Map<String, Object> getPayload() {
        return this.payload;
    }

    public void setPayload(Map<String, Object> payload) {
        this.payload = payload;
    }
}
