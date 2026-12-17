package com.sdkwork.im.backend.api.generated

data class JournalReplayStatusView(
    val status: String,
    val mode: String,
    val databaseConfigured: Boolean,
    val journalReady: Boolean,
    val totalCommits: String? = null,
    val headCommitOffset: String? = null,
    val latestOccurredAt: String? = null,
    val detail: String? = null,
    val generatedAt: String
)
