package com.sdkwork.im.sdk.generated.model;

import java.util.Map;

public class CloudUpdateGameRoomRequest {
    private String name;
    private String maxMembers;
    private Map<String, Object> metadata;

    public String getName() {
        return this.name;
    }

    public void setName(String name) {
        this.name = name;
    }

    public String getMaxMembers() {
        return this.maxMembers;
    }

    public void setMaxMembers(String maxMembers) {
        this.maxMembers = maxMembers;
    }

    public Map<String, Object> getMetadata() {
        return this.metadata;
    }

    public void setMetadata(Map<String, Object> metadata) {
        this.metadata = metadata;
    }
}
