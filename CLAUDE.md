# rust-picomatch — 任务看板

## 项目目标
用 Rust 重写 [micromatch/picomatch](https://github.com/micromatch/picomatch)，确保行为与原版 1:1 对齐。验证手段为复用原项目全部单测，按 TDD 方式开发。

## 当前状态
- [x] 项目骨架初始化（Cargo、模块划分、存根实现）
- [x] JS 单测自动转换脚本完成（`scripts/convert_tests.js`）
- [x] 36 个测试文件已生成 Rust `#[test]`（约 34,000+ 行测试代码）
- [x] 编译基线已建立（`cargo test --no-run` 基本通过，少量重复函数名待修）
- [ ] 核心解析逻辑（`parse.rs`）——状态机待实现
- [ ] 扫描逻辑（`scan.rs`）——待实现
- [ ] API 层（`picomatch.rs`）——待实现
- [ ] 常量与工具函数（`constants.rs`、`utils.rs`）——待补全
- [ ] `cargo test` 全绿（最终目标）

## 模块分工（agent-team）
| 角色 | 负责模块 | 状态 |
|------|---------|------|
| Coder A | `constants.rs` + `utils.rs` + `scan.rs` | 待启动 |
| Coder B | `parse.rs`（状态机核心） | 待启动 |
| Coder C | `picomatch.rs`（API 层） | 待启动 |
| Tester | 测试转换脚本 + `cargo test` 差异报告 | 进行中 |
| Reviewer | 代码审查 + API 对齐 + 性能/安全 | 待启动 |

## 推荐实现顺序（TDD 驱动）
1. **constants + utils** → 让基础工具测试率先变绿
2. **scan** → 让 `api_scan.rs` 测试变绿
3. **parse** → 让核心匹配测试（`bash.rs`、`stars.rs`、`globstars.rs` 等）逐步变绿
4. **picomatch API 层** → 让 `api_picomatch.rs` 及选项测试变绿
5. **收尾** → 解决剩余失败用例，直至 `cargo test` 全绿

## 关键设计决策
- Regex 引擎复用 `regex` crate，核心工作是 glob → regex source 的解析逻辑。
- `PicomatchOptions` 与原项目 options 一一对应。
- 错误处理采用 `Result<T, PicomatchError>`。
- Fastpaths 优化必须保留。

## 已知问题
- 自动转换脚本对部分含 options 对象的用例标记为 `SKIP`（后续可手工补全）。
- 少量测试函数名重复（`dots-invalid.rs`、`options.rs` 等），需增强转换脚本的去重逻辑。
