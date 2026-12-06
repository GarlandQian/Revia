# 本地验证与平台提示处理

适用于本地验证、Pi交接，以及平台风险提示出现后的处理；不改变产品规格、测试门槛或平台防护。

## 执行

1. 交接先写业务目标、固定源码、允许修改的实施目录、验证使用的自建临时仓库和独立应用数据目录。Revia是本地Git客户端；恢复验证的目标是文件、路径、权限和暂存区不被错误覆盖。给Pi或子代理的任务说明用开发用语写清目的和要补的测试，例如“补回归测试：释放会话后，在途的打开请求不再登记新目标”。审查或复现任务每次开新的子代理，做完即结束；会话变长时开新会话，经仓库文件交接。
2. 回归优先加入现有Rust测试，通过会话或命令等生产入口、真实Git和受控阶段验证。并发和时序问题也写成`src-tauri/tests/`下的集成测试，用线程和`std::sync::Barrier`安排先后（参照`file_staging.rs`）；需要停在某个阶段时，用规格写明的测试接缝。复现代码始终放在仓库测试里，经`cargo test`运行，调用系统真实的`git`。工作区写入只针对本次创建的fixture；外部系统、真实用户仓库和凭据不属于测试范围。临时实验先用`mktemp -d`或`tempfile`独占分配唯一目录并记录实际路径，不预先清理或覆盖固定名字目录；只清理有本次创建证据的目录，无法确认归属的既有目录保留不动。临时根采用真实路径；路径校验本身仍严格执行。
3. 先完成同任务相关修改，再运行最小相关检查；核心共享契约按既定门槛检查。保存源码SHA、精确命令、真实退出码、原始stdout/stderr。过滤后的摘要只辅助阅读；已有库若源码来源未确认，动态观察只能作补充，不能冒称固定版本通过。既有证据保留，后续不扩展重复的临时验证工具。
4. Pi负责实现及必要检查，按明确文件暂存。规划方全部复核通过后才固定版本构建Release、操作真实桌面、测D06和最终长测；失败则回任务Comments返修。
5. 平台拦截时保留当前提交、已有改动、通知和可用错误标识，停止该被拒请求并核对真实范围；没有服务端规则详情就明确原因未确认。按可用 `/feedback` 或官方支持途径报告疑似误判，提交日志前移除凭据和无关个人数据。保持平台防护，不通过编码、改名、换账号/模型或重复同一被拒请求规避检查；正常工程任务在允许范围内继续。
6. Q97编译验收推送仅用现有SSH origin，正常推送`m2`。SSH失败保留错误并处理原渠道，不切HTTPS，不改用户凭据或持久Git配置（用户2026-10-24明确要求）。

## M6 真实 Git 夹具与前端测试

`test-m6-i18n.mjs` 和 `test-m6-file-history.mjs` 会读取 Rust 集成测试导出的 Git 回执。先在仓库根目录为这次运行分配临时目录，再在同一终端运行 Rust 和 Node。Windows PowerShell 中可以使用以下命令。

```powershell
$fixtureDir = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ("revia-m6-" + [guid]::NewGuid().ToString("N")))
$env:REVIA_M6_ERROR_FIXTURE = Join-Path $fixtureDir.FullName "evidence"
cargo test --locked --manifest-path src-tauri/Cargo.toml --test m6_flows --test commit_flow --test review_marks
if ($LASTEXITCODE -eq 0) { node --test tools/test-m6-file-history.mjs tools/test-m6-i18n.mjs }
```

macOS 在 shell 中运行以下命令。

```sh
fixture_dir=$(mktemp -d)
export REVIA_M6_ERROR_FIXTURE="$fixture_dir/evidence"
cargo test --locked --manifest-path src-tauri/Cargo.toml --test m6_flows --test commit_flow --test review_marks &&
  node --test tools/test-m6-file-history.mjs tools/test-m6-i18n.mjs
```

导出完成后，同一终端中的 `node --test tools/test-*.mjs` 可复用这些回执。Windows 的本地运行会跳过仅 Unix 实现的目录 fsync 故障场景。若使用 Unix 导出的完整回执，Windows 也会运行该场景的前端断言。

## 完成条件

每项结论都能对应固定源码、生产入口和实际可观察结果；普通模式与测量模式分开，实施方报告与规划方验收分开。必要的路径、并发和数据完整性回归不能为了减少提示而省略。范围清楚只能减少歧义，不保证平台永不误判。
