package com.sdkwork.im.sdk.generated.model;


public class CloudMember {
    private String conversationId;
    private String userId;
    private String role;
    private String state;
    private String nickname;
    private String mutedUntil;
    private String joinedAt;

    public String getConversationId() {
        return this.conversationId;
    }

    public void setConversationId(String conversationId) {
        this.conversationId = conversationId;
    }

    public String getUserId() {
        return this.userId;
    }

    public void setUserId(String userId) {
        this.userId = userId;
    }

    public String getRole() {
        return this.role;
    }

    public void setRole(String role) {
        this.role = role;
    }

    public String getState() {
        return this.state;
    }

    public void setState(String state) {
        this.state = state;
    }

    public String getNickname() {
        return this.nickname;
    }

    public void setNickname(String nickname) {
        this.nickname = nickname;
    }

    public String getMutedUntil() {
        return this.mutedUntil;
    }

    public void setMutedUntil(String mutedUntil) {
        this.mutedUntil = mutedUntil;
    }

    public String getJoinedAt() {
        return this.joinedAt;
    }

    public void setJoinedAt(String joinedAt) {
        this.joinedAt = joinedAt;
    }
}
