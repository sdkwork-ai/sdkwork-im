package com.sdkwork.im.sdk.generated

data class DataMessageListData(
    val channelId: String,
    val items: List<DataMessageView>,
    val pageInfo: DataPageInfo,
    val trimmedThroughSeq: String,
    val ackedSeq: String
)
