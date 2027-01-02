package com.sdkwork.im.sdk.generated.model;

import java.util.List;

public class DataMessageListData {
    private String channelId;
    private List<DataMessageView> items;
    private DataPageInfo pageInfo;
    private String trimmedThroughSeq;
    private String ackedSeq;

    public String getChannelId() {
        return this.channelId;
    }

    public void setChannelId(String channelId) {
        this.channelId = channelId;
    }

    public List<DataMessageView> getItems() {
        return this.items;
    }

    public void setItems(List<DataMessageView> items) {
        this.items = items;
    }

    public DataPageInfo getPageInfo() {
        return this.pageInfo;
    }

    public void setPageInfo(DataPageInfo pageInfo) {
        this.pageInfo = pageInfo;
    }

    public String getTrimmedThroughSeq() {
        return this.trimmedThroughSeq;
    }

    public void setTrimmedThroughSeq(String trimmedThroughSeq) {
        this.trimmedThroughSeq = trimmedThroughSeq;
    }

    public String getAckedSeq() {
        return this.ackedSeq;
    }

    public void setAckedSeq(String ackedSeq) {
        this.ackedSeq = ackedSeq;
    }
}
