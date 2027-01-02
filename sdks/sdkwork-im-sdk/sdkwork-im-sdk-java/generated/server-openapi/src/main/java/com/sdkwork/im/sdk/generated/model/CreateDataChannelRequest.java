package com.sdkwork.im.sdk.generated.model;

import java.util.List;
import java.util.Map;

public class CreateDataChannelRequest {
    private String name;
    private String mode;
    private String deliveryClass;
    private List<String> allowedProtocols;
    private String directPeerPrincipalId;
    private String directPeerPrincipalKind;
    private Integer maxMembers;
    private String maxPayloadBytes;
    private String ttlMs;
    private Integer maxRetainedMessages;
    private Map<String, String> metadata;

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

    public String getDirectPeerPrincipalId() {
        return this.directPeerPrincipalId;
    }

    public void setDirectPeerPrincipalId(String directPeerPrincipalId) {
        this.directPeerPrincipalId = directPeerPrincipalId;
    }

    public String getDirectPeerPrincipalKind() {
        return this.directPeerPrincipalKind;
    }

    public void setDirectPeerPrincipalKind(String directPeerPrincipalKind) {
        this.directPeerPrincipalKind = directPeerPrincipalKind;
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

    public Map<String, String> getMetadata() {
        return this.metadata;
    }

    public void setMetadata(Map<String, String> metadata) {
        this.metadata = metadata;
    }
}
