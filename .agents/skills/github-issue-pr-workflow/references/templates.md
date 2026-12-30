# Issue & PR Templates

Use these templates with `gh issue create --body-file` and `gh pr create --body-file`.

## Issue Template (Bug / Enhancement)

```markdown
## 阶段 / 优先级
`v0.1.x | v0.2 | v0.3+` · `高 | 中 | 低`

## 背景与现状
- 描述当前问题或缺失的能力，尽量引用具体文件路径（如 `src-tauri/src/automation/mod.rs`）。

## 参考产品（可选）
- 列出借鉴的同类开源/成熟工具及具体特性。

## 建议方案
1. ...
2. ...

## 验收标准
- [ ] ...
- [ ] 补充或更新相关测试 / 文档 / 多语言文案（如适用）
```

## Pull Request Template

```markdown
## Summary
简要说明本次改动解决什么问题或新增什么能力。

Closes #<issue-number>

## Changes
- 关键改动点 1（附文件路径）
- 关键改动点 2

## Verification
- [ ] `npm run build`
- [ ] `cargo test --manifest-path src-tauri/Cargo.toml`
- [ ] `cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings`
- [ ] 手动验证项（如托盘菜单、辅助功能权限、中英文切换、多显示器等）

## Notes / Risks
- 兼容性说明、Feature Flag、待跟进事项（如有）
```
