package com.sdkwork.im.sdk.generated.model;


public class DataPublishResultView {
    private Boolean duplicate;
    private String deliveredLinks;
    private String droppedLinks;
    private DataMessageView message;

    public Boolean getDuplicate() {
        return this.duplicate;
    }

    public void setDuplicate(Boolean duplicate) {
        this.duplicate = duplicate;
    }

    public String getDeliveredLinks() {
        return this.deliveredLinks;
    }

    public void setDeliveredLinks(String deliveredLinks) {
        this.deliveredLinks = deliveredLinks;
    }

    public String getDroppedLinks() {
        return this.droppedLinks;
    }

    public void setDroppedLinks(String droppedLinks) {
        this.droppedLinks = droppedLinks;
    }

    public DataMessageView getMessage() {
        return this.message;
    }

    public void setMessage(DataMessageView message) {
        this.message = message;
    }
}
