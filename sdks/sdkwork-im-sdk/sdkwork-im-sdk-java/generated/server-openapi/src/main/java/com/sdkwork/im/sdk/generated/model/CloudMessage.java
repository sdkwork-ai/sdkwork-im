package com.sdkwork.im.sdk.generated.model;

import java.util.Map;

public class CloudMessage {
    private String conversationId;
    private String messageId;
    private String messageSeq;
    private String senderKind;
    private String senderUserId;
    private String clientMsgId;
    private String messageType;
    private Map<String, Object> payload;
    private String replyToMessageId;
    private String status;
    private String createdAt;
    private String updatedAt;
    private String editedAt;
    private String recalledAt;

    public String getConversationId() {
        return this.conversationId;
    }

    public void setConversationId(String conversationId) {
        this.conversationId = conversationId;
    }

    public String getMessageId() {
        return this.messageId;
    }

    public void setMessageId(String messageId) {
        this.messageId = messageId;
    }

    public String getMessageSeq() {
        return this.messageSeq;
    }

    public void setMessageSeq(String messageSeq) {
        this.messageSeq = messageSeq;
    }

    public String getSenderKind() {
        return this.senderKind;
    }

    public void setSenderKind(String senderKind) {
        this.senderKind = senderKind;
    }

    public String getSenderUserId() {
        return this.senderUserId;
    }

    public void setSenderUserId(String senderUserId) {
        this.senderUserId = senderUserId;
    }

    public String getClientMsgId() {
        return this.clientMsgId;
    }

    public void setClientMsgId(String clientMsgId) {
        this.clientMsgId = clientMsgId;
    }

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

    public String getReplyToMessageId() {
        return this.replyToMessageId;
    }

    public void setReplyToMessageId(String replyToMessageId) {
        this.replyToMessageId = replyToMessageId;
    }

    public String getStatus() {
        return this.status;
    }

    public void setStatus(String status) {
        this.status = status;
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

    public String getEditedAt() {
        return this.editedAt;
    }

    public void setEditedAt(String editedAt) {
        this.editedAt = editedAt;
    }

    public String getRecalledAt() {
        return this.recalledAt;
    }

    public void setRecalledAt(String recalledAt) {
        this.recalledAt = recalledAt;
    }
}
