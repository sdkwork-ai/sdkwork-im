package com.sdkwork.im.backend.api.generated.model;


public class CloudCredentialRotation {
    private Boolean accepted;
    private String resourceId;
    private String status;
    private CloudCredential credential;
    private String secret;

    public Boolean getAccepted() {
        return this.accepted;
    }

    public void setAccepted(Boolean accepted) {
        this.accepted = accepted;
    }

    public String getResourceId() {
        return this.resourceId;
    }

    public void setResourceId(String resourceId) {
        this.resourceId = resourceId;
    }

    public String getStatus() {
        return this.status;
    }

    public void setStatus(String status) {
        this.status = status;
    }

    public CloudCredential getCredential() {
        return this.credential;
    }

    public void setCredential(CloudCredential credential) {
        this.credential = credential;
    }

    public String getSecret() {
        return this.secret;
    }

    public void setSecret(String secret) {
        this.secret = secret;
    }
}
