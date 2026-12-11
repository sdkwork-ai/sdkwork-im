# SDKWork IM 整改状态（2026-12-11）

- Status: active
- Owner: `im-platform`
- Supersedes status claims in: `REVIEW-20261021-im-full-audit-and-commercial-readiness.md`
  (historical findings remain valid as history; the "fixed" markings in
  that document must be re-read against this file)
- Application: `chat` — still **pre-launch** (`publish.status=DRAFT`, all
  artifacts disabled). Nothing in this document is a release claim.

## 1. 已实施并验证（本轮提交，main）

| 项 | 内容 | 验证 |
|---|---|---|
| SEQ-1 / P1-D1 尾巴 | Redis 序号分配每次 refill 都查 PostgreSQL 高水位；无高水位源时 fail-closed；并发预留不再覆盖仍有效的本地批次 | `cargo test -p im-adapters-redis-cache seq_allocator` 9 passed |
| P0-6 Calls epoch | epoch 改为按会话已存 epoch 递增分配（`allocate_epoch_after`），重启不再批量误拒 | `cargo test -p calls-service epoch_allocation` 2 passed |
| P0-3 租户门禁 + 保留清理 | `organization-isolation.spec.json` 批准 retention 全表与 keyset outbox 形状；保留级联改为行级有界删除 + 会话行防孤儿守卫；删除宏隐藏 SQL | `pnpm run test:tenant-isolation-standard` PASS（13 单测 + 695 文件扫描 0 缺口）；retention 单测 10 passed |
| P0-5 Automation 序号 | `CommitJournal::next_ordering_seq`（PG/内存实现）；缓存未命中/冲突时从 journal 同步并有界重试 | `cargo test -p automation-service` 全过，含重启碰撞回归测试 |
| P0-4 Social | materialize 层冲突校验（friend_request/user_block/direct_chat 的 DO NOTHING 后 payload 核验）、friendship 禁止静默覆写活跃行、block release 区分重放与误操作；submit 路径增加 PG 权威预检（request_id、pair 两向 pending、active friendship、active block），存储错误 fail-closed；假跨实例锁更名为诚实 `ensure_*_authority_available` | `cargo test -p social-service --lib` 42 passed |
| P1-D10 通知租约 | `complete_task`/`fail_task` 增加 `lease_expires_at` fencing 令牌（PG 谓词 + 0 行三态判定；内存/磁盘实现同步） | `cargo test -p notification-service` 全过 |
| P1-D7 搜索 | 游标改共享签名 keyset（`sdkwork-im-keyset-cursor`，scope 绑定 tenant/org/principal）；删除四条 COUNT SQL；`total_count` 改 `Option`（cursor 模式为 `None`） | search_store 13 tests passed；`check-pagination` passed |
| P1-C1/C2/C3、P1-C5 | WS 全部发送加写超时（默认 10s，env 可调）；TCP/UDP 监听器瞬时错误退避续跑；断连清理进 `spawn_blocking`；gRPC watch tick 进 blocking 池 | `cargo test -p session-gateway --lib` 79 passed |
| P1-C7（部分） | Redis 路由绑定加 TTL（默认 24h）；cluster-bus PUBLISH 接收者数为 0 时报错不再谎报投递 | redis-cache + session-gateway 测试通过 |
| P1-C11/C8（部分） | `search_path`/`statement_timeout`/`lock_timeout`(新增默认 5s) 改为连接启动参数；删除每 checkout 的 `SET search_path`（journal + social adapter） | 三 crate check/test 通过；隔离门禁复跑 0 缺口 |
| P1-C12 | 成员可见性缓存只缓存确定性拒绝，瞬时错误不负缓存 | session-gateway 测试通过 |
| P1-D13 | 桌面 SQLite 版本升级保全 pending 发送队列（收割→重建→恢复，claim 清除、attempt 保留） | Tauri lib 37 passed，含升级保全回归测试 |

本轮提交：`0a7d75c6`、`a9c6651f`、`fb57057e`、`36e5e73d`、`b0a59e37`、`cd9d5448`、`6f25f554`、`e39db00f`。

## 2. 已知未关闭（按原编号，不得对外宣称完成）

- **P0-1/P0-2 发布与可复现构建**：仍 DRAFT、34/34 产物未启用、无 tag；`commercial-readiness` 仍因兄弟仓
  `sdkwork-agents` lock 漂移（`lucide-react@catalog:`）与 H5 循环依赖（`sdkwork-im-h5-chat ↔ sdkwork-im-h5-user`）
  在 frozen-lockfile 阶段失败。处置：与兄弟仓对齐冻结 SHA 并同步 lock；解环 H5（抽共享包或单向依赖）。
- **P0-8/P0-9 证据**：容量证据仍为回填（32 连接/64 消息 materializer 硬编码数字），无 k6 压测拓扑；
  SBOM 仍只含产物自身、无 committed image-lock、K8s 源清单 `:latest`。
- **P1-D5** 迁移 0001 单事务 ~220 语句，超时仍仅是文件头注释；**8/12 迁移无 down**。
- **P1-D6** Ops 每秒全表聚合未做增量改造。
- **P1-D8** RTC 状态仍为整 JSONB 重写（需拆 `im_rtc_signals` 追加表 + 迁移 0013 + 兼容读）。
- **P1-D14** Realtime 窗口仍整窗 DELETE+重插、fanout 串行单失败中断。
- **P1-C4（尾）** 进程级停机总 deadline 未做（`with_graceful_shutdown` 仍无界，draining 在 serve 返回后）。
- **P1-C6** link framing `select!` 部分帧丢弃（需可恢复缓冲读取状态机）。
- **P1-C8/C9（尾）** journal 本地池已加超时启动参数；blocking 池并发上限仍无应用层约束；RTC store 的无条件 `block_in_place` 未收口。
- **P1-C10** Conversation 全局 `RwLock` 跨 PG 事务未拆分（per-conversation 分片锁为目标；本轮仅确认形状）。
- **P1-A9**（承接上轮）后端 social runtime 列表整表问题未复验销号；§5 的 operationId 平价（~37 条）与参数命名分歧（14 条）、`head-openapi.yaml` int64 违规、RPC 平价 32/163 未处理。
- **前端 H-1/H-2**（Flutter 手填 tenant 门控、PC 解 JWT 门控）**H-3**（H5 默认路由超出 PRD/TECH 边界）**H-4/M-1/M-2/M-3/M-5**（遗留用户页假充值、PC 伪造空读、H5 CMS 裸 fetch、黑名单/Moments 无界、PC localStorage 业务状态）均未处理。
- **安全尾巴**：dev JWT 回退密钥仍在二进制（靠环境字符串分类）；system-actor 兜底仍在；
  `unwrap/expect` 与 workspace deny 的执行不一致；85 处 `unsafe` 部分站点无逐站 `// SAFETY:`。
- **商业域缺失**（承接上轮未复验推翻）：计费/计量/配额、GDPR 删除/导出、Alertmanager/DB 告警、
  AGPL 与 `COMMERCIAL-LICENSE.md` 冲突、版本/弃用/SLA 政策。
- **文档**：`docs/architecture/tech/` 1,178 个历史分片与 README/TECH 的 7 处现存矛盾未清理
  （需枚举路径+人工确认的归档操作，禁止 agent 擅自删除）。

## 3. 数据库双引擎结论（不变）

服务端仅 PostgreSQL（引擎层硬拒绝 SQLite，由 TECH §10 明文决策）；SQLite 仅桌面客户端
离线缓存（本轮修复升级丢队列）。缺口仍在：down 迁移 8/12 缺失、迁移 0001 超时未执行化、
高增长表无分区/归档策略。双引擎服务端对等不是目标；目标是 PG 高可用 + 客户端增量迁移。

## 4. 下一轮顺序（建议）

1. P0-2 构建可复现（lock 对齐 + H5 解环）→ `commercial-readiness` 全绿为验收。
2. D6/D14/D8 性能与写放大三件套（增量聚合、窗口增量、signals 拆表）。
3. C10 全局锁拆分（per-conversation 分片）+ C6 framing 状态机 + C4 停机 deadline。
4. API 平价收口（manifest 由 OpenAPI 生成或 CI 四维比对）+ 前端 H/M 批次。
5. 真实容量/HA/供应链证据（专用拓扑压测、真实 SBOM、digest 锁定）→ 方可讨论离开 DRAFT。
