# OCE Retrieval Evaluation

- Date: 2026-12-13
- Service: `http://192.168.8.180:8986`
- Config: `baseline-pg19-pgvector1.0`
- Service build: `f1e7b8b`
- Repository: `repos/cc-switch`
- Repository SHA: `40cac1a68edf8c9e7b3a89125cf40bb93a348404`
- Queries: 100
- Source blobs considered: 1031
- Upload failures: 0
- Peak process RSS: 111824.0 MB
- Elapsed: 427.9 s
- Scoring: Top-1 (1 pt, ranking ceiling) + nDCG@10 (0..1 pt, result usability)

## Total

| Points / 200 | Top-1 | Mean nDCG@10 | Score % |
|---:|---:|---:|---:|
| 148.92 | 69 / 100 (69.0%) | 0.799 | 74.5% |

- Invalid numbered lines (all queries): 0

## Categories

| Category | Top-1 | Mean nDCG@10 | Points |
|---|---:|---:|---:|
| api_usage | 5 / 10 | 0.756 | 12.56 / 20 |
| architecture_understanding | 6 / 10 | 0.815 | 14.15 / 20 |
| call_chain | 7 / 10 | 0.626 | 13.26 / 20 |
| component_location | 8 / 10 | 0.882 | 16.82 / 20 |
| configuration_lookup | 6 / 10 | 0.852 | 14.52 / 20 |
| cross_language | 9 / 10 | 0.751 | 16.51 / 20 |
| error_handling | 5 / 10 | 0.737 | 12.37 / 20 |
| file_exact_match | 8 / 10 | 0.863 | 16.63 / 20 |
| semantic_feature | 6 / 10 | 0.776 | 13.76 / 20 |
| symbol_location | 9 / 10 | 0.934 | 18.34 / 20 |

## Details

### Q01 (file_exact_match, difficulty 1)
- Query: Cargo 依赖配置文件在哪里？
- Expected: src-tauri/Cargo.toml
- Top-10: src-tauri/Cargo.toml, docs/user-manual/zh/5-faq/5.1-config-files.md, src-tauri/src/codex_config.rs, src-tauri/src/config.rs, .github/dependabot.yml, src-tauri/src/hermes_config.rs, src-tauri/tests/app_config_load.rs, docs/user-manual/ja/5-faq/5.1-config-files.md, src-tauri/src/app_config.rs, pnpm-workspace.yaml
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 844 ms

### Q02 (file_exact_match, difficulty 1)
- Query: Node.js 的 package.json 在哪里？
- Expected: package.json
- Top-10: package.json, .node-version, pnpm-lock.yaml, pnpm-workspace.yaml, scripts/generate-download-manifest.mjs, tsconfig.node.json, scripts/rewrite-updater-manifest.mjs, src/i18n/locales/zh.json, src/i18n/locales/en.json, src/lib/api/config.ts
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 730 ms

### Q03 (file_exact_match, difficulty 1)
- Query: TypeScript 的配置文件在哪里？
- Expected: tsconfig.json
- Top-10: tsconfig.json, tsconfig.node.json, src/vite-env.d.ts, vite.config.ts, src-tauri/src/services/omo.rs, src-tauri/src/opencode_config.rs, src/lib/api/config.ts, src-tauri/src/config.rs, src-tauri/src/codex_config.rs, src-tauri/src/openclaw_config.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 702 ms

### Q04 (configuration_lookup, difficulty 2)
- Query: Tauri 的主窗口配置在哪里？
- Expected: src-tauri/tauri.conf.json
- Top-10: src-tauri/tauri.windows.conf.json, src-tauri/tauri.conf.json, src-tauri/src/app_config.rs, src-tauri/src/settings.rs, src-tauri/src/config.rs, src-tauri/src/main.rs, src-tauri/src/commands/config.rs, src-tauri/src/commands/settings.rs, src-tauri/Cargo.toml, src-tauri/src/claude_desktop_config.rs
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 1698 ms

### Q05 (configuration_lookup, difficulty 2)
- Query: Vite 的构建配置文件是哪个？
- Expected: vite.config.ts
- Top-10: vite.config.ts, src/vite-env.d.ts, vitest.config.ts, tsconfig.node.json, postcss.config.cjs, tsconfig.json, src/utils/grokBuildConfig.ts, docs/user-manual/zh/5-faq/5.1-config-files.md, src/lib/api/config.ts, src/utils/grokBuildConfig.test.ts
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1556 ms

### Q06 (configuration_lookup, difficulty 2)
- Query: Tailwind CSS 的配置在哪里？
- Expected: tailwind.config.cjs
- Top-10: tailwind.config.cjs, postcss.config.cjs, vite.config.ts, src-tauri/src/commands/config.rs, src/lib/api/config.ts, src-tauri/src/config.rs, src-tauri/src/app_config.rs, docs/user-manual/zh/5-faq/5.1-config-files.md, src/components/providers/forms/CommonConfigEditor.tsx, src/config/appConfig.tsx
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 751 ms

### Q07 (configuration_lookup, difficulty 2)
- Query: i18n 的中文翻译文件在哪里？
- Expected: src/i18n/locales/zh.json
- Top-10: src/i18n/index.ts, src/i18n/locales/zh.json, tests/config/managementListLocales.test.ts, tests/config/toolManagementLocales.test.ts, tests/config/localeCoverage.test.ts, src/i18n/locales/en.json, src/i18n/locales/zh-TW.json, tests/config/xaiOauthLocales.test.ts, src/i18n/locales/ja.json, src/components/settings/LanguageSettings.tsx
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 747 ms

### Q08 (semantic_feature, difficulty 2)
- Query: MCP 服务器配置的管理逻辑在哪里？
- Expected: src-tauri/src/services/mcp.rs, src/lib/api/mcp.ts
- Top-10: src-tauri/src/commands/mcp.rs, src-tauri/src/mcp/mod.rs, src-tauri/src/mcp/codex.rs, src-tauri/src/services/mcp.rs, src/lib/api/mcp.ts, src-tauri/src/mcp/hermes.rs, src-tauri/src/opencode_config.rs, src-tauri/src/claude_mcp.rs, src-tauri/src/gemini_mcp.rs, src-tauri/src/app_config.rs
- Top-1: 0 | nDCG@10: 0.474 | Points: 0.47 / 2
- Invalid numbered lines: 0
- Elapsed: 1803 ms

### Q09 (semantic_feature, difficulty 3)
- Query: Provider 的增删改查操作在哪里实现？
- Expected: src-tauri/src/services/provider/mod.rs, src/lib/api/providers.ts
- Top-10: src/lib/api/providers.ts, src-tauri/src/services/provider/mod.rs, src/hooks/useProviderActions.ts, src-tauri/src/commands/provider.rs, src-tauri/src/hermes_config.rs, src/components/universal/UniversalProviderPanel.tsx, src-tauri/src/database/dao/providers.rs, src-tauri/src/services/provider/live.rs, src/components/providers/ProviderList.tsx, src/App.tsx
- Top-1: 1 | nDCG@10: 0.860 | Points: 1.86 / 2
- Invalid numbered lines: 0
- Elapsed: 1810 ms

### Q10 (semantic_feature, difficulty 2)
- Query: 自动启动功能的实现代码在哪里？
- Expected: src-tauri/src/auto_launch.rs
- Top-10: src-tauri/src/auto_launch.rs, src-tauri/src/tray.rs, src-tauri/src/commands/settings.rs, src-tauri/src/lib.rs, src/hooks/useSettings.ts, src-tauri/src/settings.rs, src-tauri/src/services/proxy.rs, src-tauri/src/app_config.rs, src/components/settings/SettingsPage.tsx, src/components/settings/WebdavSyncSection.tsx
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1847 ms

### Q11 (semantic_feature, difficulty 3)
- Query: Session 使用统计的计算逻辑在哪里？
- Expected: src-tauri/src/services/session_usage.rs
- Top-10: src-tauri/src/services/session_usage_grokbuild.rs, src-tauri/src/services/session_usage.rs, src-tauri/src/services/session_usage_opencode.rs, src-tauri/src/services/usage_stats.rs, src-tauri/src/services/session_usage_codex.rs, src-tauri/src/services/session_usage_gemini.rs, src-tauri/src/services/session_usage_pi.rs, src/lib/api/usage.ts, src-tauri/src/proxy/session.rs, src-tauri/src/commands/usage.rs
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 1562 ms

### Q12 (semantic_feature, difficulty 2)
- Query: 技能（Skills）同步的实现在哪里？
- Expected: src-tauri/src/services/skill.rs, src/lib/api/skills.ts
- Top-10: src-tauri/src/services/skill.rs, src/lib/api/skills.ts, src-tauri/src/commands/skill.rs, src/components/skills/UnifiedSkillsPanel.tsx, src/hooks/useSkills.ts, src-tauri/src/database/dao/skills.rs, src-tauri/src/settings.rs, src/App.tsx, src/components/skills/SkillsPage.tsx, src-tauri/src/services/sync_protocol.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1819 ms

### Q13 (component_location, difficulty 2)
- Query: Provider 图标选择器组件在哪里？
- Expected: src/components/IconPicker.tsx
- Top-10: src/components/providers/ProviderCard.tsx, src/components/ProviderIcon.tsx, src/components/providers/forms/ProviderPresetSelector.tsx, src/components/IconPicker.tsx, src/utils/providerIcon.ts, tests/components/ProviderPresetSelector.test.tsx, src/components/providers/forms/ProviderForm.tsx, src/components/providers/ProviderList.tsx, src/components/providers/AddProviderDialog.tsx, src/utils/providerIcon.test.ts
- Top-1: 0 | nDCG@10: 0.431 | Points: 0.43 / 2
- Invalid numbered lines: 0
- Elapsed: 744 ms

### Q14 (component_location, difficulty 2)
- Query: MCP 配置向导弹窗组件在哪里？
- Expected: src/components/mcp/McpWizardModal.tsx
- Top-10: src/components/mcp/UnifiedMcpPanel.tsx, docs/user-manual/zh/3-extensions/3.1-mcp.md, src/components/mcp/McpFormModal.tsx, src/config/mcpPresets.ts, src/components/mcp/McpWizardModal.tsx, src-tauri/src/commands/mcp.rs, docs/user-manual/ja/3-extensions/3.1-mcp.md, docs/user-manual/en/3-extensions/3.1-mcp.md, src/components/deeplink/McpConfirmation.tsx, tests/components/McpFormModal.test.tsx
- Top-1: 0 | nDCG@10: 0.387 | Points: 0.39 / 2
- Invalid numbered lines: 0
- Elapsed: 1861 ms

### Q15 (component_location, difficulty 2)
- Query: 深色模式切换的 Hook 在哪里？
- Expected: src/hooks/useDarkMode.ts
- Top-10: src/hooks/useDarkMode.ts, src/hooks/useSettings.ts, src/components/AppSwitcher.tsx, src/components/ui/switch.tsx, src/components/profiles/ProfileSwitcher.tsx, src/components/providers/forms/hooks/useModelState.ts, docs/user-manual/zh/2-providers/2.2-switch.md, tests/hooks/useSettings.test.tsx, src/components/providers/forms/hooks/useOmoModelSource.ts, src/hooks/useDirectorySettings.ts
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 807 ms

### Q16 (component_location, difficulty 2)
- Query: Button 这个 UI 组件在哪里定义？
- Expected: src/components/ui/button.tsx
- Top-10: src/components/ui/button.tsx, src/components/ui/command.tsx, src/components/ui/dialog.tsx, src/components/ui/dropdown-menu.tsx, src/components/ui/label.tsx, src/components/ui/switch.tsx, src/components/ui/badge.tsx, src/components/common/FullScreenPanel.tsx, src/components/ui/tabs.tsx, src/components/ui/scroll-area.tsx
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1516 ms

### Q17 (api_usage, difficulty 2)
- Query: 如何调用 Tauri 的文件对话框打开文件？
- Expected: src/lib/api/config.ts, src-tauri/src/commands/config.rs
- Top-10: src-tauri/src/commands/import_export.rs, src-tauri/src/commands/prompt.rs, src-tauri/src/proxy/handlers.rs, src-tauri/src/lib.rs, src-tauri/src/commands/misc.rs, src-tauri/src/commands/config.rs, src/lib/api/settings.ts, src-tauri/src/commands/omo.rs, src/lib/api/omo.ts, src/lib/api/workspace.ts
- Top-1: 0 | nDCG@10: 0.135 | Points: 0.14 / 2
- Invalid numbered lines: 0
- Elapsed: 1815 ms

### Q18 (api_usage, difficulty 3)
- Query: 前端如何监听 Tauri 的自定义事件？
- Expected: src/hooks/useTauriEvent.ts
- Top-10: src/hooks/useTauriEvent.ts, src-tauri/src/usage_events.rs, src/hooks/useUsageEventBridge.ts, src/App.tsx, src/lib/windowActivity.ts, src-tauri/src/proxy/handlers.rs, src-tauri/src/lib.rs, src-tauri/src/commands/misc.rs, src/hooks/useUsageCacheBridge.ts, src/lib/api/providers.ts
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1828 ms

### Q19 (api_usage, difficulty 2)
- Query: Proxy 代理配置的 API 调用在哪里？
- Expected: src/lib/api/proxy.ts
- Top-10: src/lib/api/proxy.ts, src-tauri/src/services/proxy.rs, src/types/proxy.ts, src/lib/query/proxy.ts, src-tauri/src/commands/proxy.rs, src-tauri/src/proxy/http_client.rs, src/components/proxy/ProxyPanel.tsx, src-tauri/src/lib.rs, src/lib/api/globalProxy.ts, src/hooks/useGlobalProxy.ts
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1877 ms

### Q20 (api_usage, difficulty 2)
- Query: 如何调用后端的 Provider 切换命令？
- Expected: src/lib/api/providers.ts, src-tauri/src/commands/provider.rs
- Top-10: src-tauri/src/services/provider/mod.rs, src-tauri/src/commands/provider.rs, src-tauri/src/commands/proxy.rs, src-tauri/src/services/proxy.rs, src/lib/api/providers.ts, src/hooks/useProviderActions.ts, src/lib/query/mutations.ts, src-tauri/src/proxy/forwarder.rs, src/App.tsx, src-tauri/src/services/provider/live.rs
- Top-1: 0 | nDCG@10: 0.534 | Points: 0.53 / 2
- Invalid numbered lines: 0
- Elapsed: 1458 ms

### Q21 (error_handling, difficulty 3)
- Query: 前端如何处理 API 调用错误？
- Expected: src/utils/errorUtils.ts, src/lib/frontendLogger.ts
- Top-10: src/lib/api/model-fetch.ts, src/main.tsx, src/components/providers/ProviderList.tsx, src/components/providers/forms/CodexOAuthSection.tsx, src/components/providers/forms/CopilotAuthSection.tsx, src/contexts/UpdateContext.tsx, src/components/FrontendErrorBoundary.tsx, src-tauri/src/proxy/handlers.rs, src/lib/errors/skillErrorParser.ts, src/lib/frontendLogger.ts
- Top-1: 0 | nDCG@10: 0.110 | Points: 0.11 / 2
- Invalid numbered lines: 0
- Elapsed: 1830 ms

### Q22 (error_handling, difficulty 2)
- Query: Rust 后端的统一错误类型定义在哪里？
- Expected: src-tauri/src/error.rs
- Top-10: src-tauri/src/error.rs, src-tauri/src/proxy/error.rs, src-tauri/src/proxy/error_mapper.rs, src/utils/errorUtils.ts, src-tauri/src/init_status.rs, src/lib/errors/skillErrorParser.ts, tests/utils/errorUtils.test.ts, src-tauri/src/proxy/types.rs, src-tauri/src/database/schema.rs, src-tauri/src/database/mod.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 2179 ms

### Q23 (error_handling, difficulty 3)
- Query: React 组件的错误边界在哪里定义？
- Expected: src/components/FrontendErrorBoundary.tsx
- Top-10: src/components/FrontendErrorBoundary.tsx, tests/components/FrontendErrorBoundary.test.tsx, src/components/ui/scroll-area.tsx, src/components/ui/button.tsx, src/components/proxy/AutoFailoverConfigPanel.tsx, src/components/env/EnvWarningBanner.tsx, src/components/providers/forms/CodexConfigSections.tsx, src/components/ui/alert.tsx, src/components/ui/badge.tsx, src/components/providers/forms/CodexFormFields.tsx
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1681 ms

### Q24 (architecture_understanding, difficulty 3)
- Query: 系统托盘的实现和事件处理在哪里？
- Expected: src-tauri/src/tray.rs
- Top-10: src-tauri/src/lib.rs, src-tauri/src/tray.rs, src-tauri/src/settings.rs, src/App.tsx, src-tauri/src/commands/profile.rs, src-tauri/src/usage_events.rs, src/lib/api/providers.ts, src/lib/platform.ts, src-tauri/src/lightweight.rs, src-tauri/capabilities/default.json
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 1849 ms

### Q25 (architecture_understanding, difficulty 3)
- Query: 应用初始化状态管理的实现在哪里？
- Expected: src-tauri/src/init_status.rs
- Top-10: src-tauri/src/store.rs, src-tauri/src/lib.rs, src/App.tsx, src/main.tsx, src-tauri/src/init_status.rs, src/components/providers/forms/hooks/useCodexConfigState.ts, src-tauri/src/app_config.rs, src/components/providers/forms/hooks/useOpencodeFormState.ts, src-tauri/src/usage_events.rs, src/components/providers/forms/hooks/useGeminiConfigState.ts
- Top-1: 0 | nDCG@10: 0.387 | Points: 0.39 / 2
- Invalid numbered lines: 0
- Elapsed: 801 ms

### Q26 (architecture_understanding, difficulty 3)
- Query: WebDAV 自动同步的调度逻辑在哪里？
- Expected: src-tauri/src/services/webdav_auto_sync.rs
- Top-10: src/components/settings/WebdavSyncSection.tsx, src-tauri/src/services/webdav_auto_sync.rs, src-tauri/src/commands/webdav_sync.rs, src-tauri/src/services/webdav_sync.rs, src/lib/api/settings.ts, src/i18n/locales/zh.json, src-tauri/src/settings.rs, src-tauri/src/services/s3_auto_sync.rs, src-tauri/src/lib.rs, src/App.tsx
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 397 ms

### Q27 (cross_language, difficulty 3)
- Query: 前端如何调用后端的 MCP 命令？
- Expected: src/lib/api/mcp.ts, src-tauri/src/commands/mcp.rs
- Top-10: src/lib/api/mcp.ts, src-tauri/src/commands/mcp.rs, src/config/mcpPresets.ts, src-tauri/src/lib.rs, src/i18n/locales/ja.json, src/i18n/locales/zh.json, src/hooks/useMcp.ts, src-tauri/src/services/mcp.rs, deplink.html, src-tauri/src/mcp/mod.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1894 ms

### Q28 (cross_language, difficulty 3)
- Query: Provider 的前后端类型定义在哪里？
- Expected: src/types.ts, src-tauri/src/provider.rs
- Top-10: src/lib/api/providers.ts, src/config/piProviderPresets.ts, src/components/providers/forms/ProviderForm.tsx, src/config/universalProviderPresets.ts, src/components/providers/ProviderList.tsx, src/lib/schemas/provider.ts, src/components/providers/ProviderCard.tsx, src/hooks/useProviderActions.ts, src/components/providers/forms/PiProviderForm.tsx, src/utils/providerCapabilities.ts
- Top-1: 0 | nDCG@10: 0.000 | Points: 0.00 / 2
- Invalid numbered lines: 0
- Elapsed: 2034 ms

### Q29 (cross_language, difficulty 3)
- Query: 前端如何接收后端推送的使用统计事件？
- Expected: src/hooks/useUsageEventBridge.ts, src-tauri/src/usage_events.rs
- Top-10: src-tauri/src/usage_events.rs, src/hooks/useUsageEventBridge.ts, src-tauri/src/proxy/response_processor.rs, src/hooks/useUsageCacheBridge.ts, src-tauri/src/services/session_usage.rs, src/components/usage/UsageDashboard.tsx, src-tauri/src/services/session_usage_grokbuild.rs, src-tauri/src/proxy/handlers.rs, deplink.html, src-tauri/src/commands/misc.rs
- Top-1: 1 | nDCG@10: 0.860 | Points: 1.86 / 2
- Invalid numbered lines: 0
- Elapsed: 1817 ms

### Q30 (semantic_feature, difficulty 2)
- Query: Deeplink 导入配置的处理逻辑在哪里？
- Expected: src-tauri/src/commands/deeplink.rs, src/components/DeepLinkImportDialog.tsx
- Top-10: src/components/DeepLinkImportDialog.tsx, src-tauri/src/commands/deeplink.rs, src-tauri/src/deeplink/provider.rs, src/lib/api/deeplink.ts, src-tauri/src/deeplink/prompt.rs, src-tauri/src/deeplink/mod.rs, src-tauri/src/lib.rs, src-tauri/src/deeplink/parser.rs, src-tauri/src/deeplink/mcp.rs, src-tauri/src/deeplink/skill.rs
- Top-1: 1 | nDCG@10: 0.860 | Points: 1.86 / 2
- Invalid numbered lines: 0
- Elapsed: 1796 ms

### Q31 (symbol_location, difficulty 2)
- Query: `add_provider` 函数在哪个 Rust 文件定义？
- Expected: src-tauri/src/commands/provider.rs
- Top-10: src-tauri/src/commands/provider.rs, src-tauri/src/services/provider/pi.rs, src-tauri/src/opencode_config.rs, src-tauri/src/services/provider/mod.rs, src-tauri/src/pi_config/mod.rs, src-tauri/src/proxy/providers/mod.rs, src-tauri/src/proxy/forwarder.rs, src-tauri/src/hermes_config.rs, src/lib/api/providers.ts, src-tauri/src/session_manager/providers/mod.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1999 ms

### Q32 (symbol_location, difficulty 2)
- Query: `get_providers` 函数的实现位置？
- Expected: src-tauri/src/commands/provider.rs
- Top-10: src-tauri/src/commands/provider.rs, src-tauri/src/hermes_config.rs, src-tauri/src/openclaw_config.rs, src-tauri/src/opencode_config.rs, src-tauri/src/proxy/handler_context.rs, src-tauri/src/provider.rs, src/lib/api/providers.ts, src/lib/query/queries.ts, src-tauri/src/commands/hermes.rs, src-tauri/src/commands/openclaw.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1560 ms

### Q33 (symbol_location, difficulty 2)
- Query: `invoke_handler` 在 lib.rs 中注册了哪些命令？
- Expected: src-tauri/src/lib.rs
- Top-10: src-tauri/src/lib.rs, src-tauri/src/commands/mod.rs, src-tauri/src/commands/provider.rs, src-tauri/src/proxy/handler_config.rs, src-tauri/src/proxy/handlers.rs, src-tauri/src/commands/misc.rs, src-tauri/src/commands/hermes.rs, src-tauri/src/proxy/server.rs, src-tauri/src/commands/openclaw.rs, src-tauri/src/commands/pi.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1849 ms

### Q34 (symbol_location, difficulty 2)
- Query: `tauri::command` 宏在哪些文件中使用？
- Expected: src-tauri/src/lib.rs, src-tauri/src/commands/*.rs
- Top-10: src-tauri/src/commands/mod.rs, src-tauri/src/commands/provider.rs, src-tauri/src/commands/misc.rs, src-tauri/src/lib.rs, src-tauri/src/claude_mcp.rs, src-tauri/src/commands/config.rs, src-tauri/src/commands/pi.rs, src-tauri/src/commands/codex_oauth.rs, src-tauri/Cargo.toml, src-tauri/src/proxy/handlers.rs
- Top-1: 1 | nDCG@10: 0.707 | Points: 1.71 / 2
- Invalid numbered lines: 0
- Elapsed: 387 ms

### Q35 (symbol_location, difficulty 2)
- Query: `auth_start_login` 函数在哪里定义？
- Expected: src-tauri/src/commands/auth.rs
- Top-10: src-tauri/src/commands/auth.rs, src/lib/api/auth.ts, src/components/providers/forms/hooks/useManagedAuth.ts, src-tauri/src/codex_config.rs, src-tauri/src/services/subscription_grok.rs, src-tauri/src/proxy/forwarder.rs, src-tauri/src/lib.rs, src-tauri/src/proxy/providers/copilot_auth.rs, src/components/providers/forms/hooks/useCodexOauth.ts, src/components/providers/forms/hooks/useXaiOauth.ts
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1843 ms

### Q36 (symbol_location, difficulty 2)
- Query: `copilot_get_models` 的实现文件是？
- Expected: src-tauri/src/commands/copilot.rs
- Top-10: src-tauri/src/commands/copilot.rs, src-tauri/src/proxy/providers/copilot_auth.rs, src/components/providers/forms/ClaudeFormFields.tsx, src/lib/api/model-fetch.ts, src-tauri/src/commands/model_fetch.rs, src/lib/api/copilot.ts, src-tauri/src/proxy/forwarder.rs, src-tauri/src/services/model_fetch.rs, src-tauri/src/proxy/providers/copilot_model_map.rs, src/config/claudeProviderPresets.ts
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1863 ms

### Q37 (symbol_location, difficulty 2)
- Query: `check_for_updates` 命令的源码位置？
- Expected: src-tauri/src/commands/misc.rs
- Top-10: src-tauri/src/commands/misc.rs, src/lib/updater.ts, src/components/settings/AboutSection.tsx, src/components/skills/UnifiedSkillsPanel.tsx, src-tauri/src/commands/settings.rs, src-tauri/src/services/skill.rs, src/contexts/UpdateContext.tsx, src/lib/api/settings.ts, src/components/DatabaseUpgrade.tsx, src-tauri/src/commands/skill.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1872 ms

### Q38 (symbol_location, difficulty 2)
- Query: `get_app_config_path` 函数在哪个文件？
- Expected: src-tauri/src/commands/config.rs
- Top-10: src-tauri/src/commands/config.rs, src-tauri/src/config.rs, src-tauri/src/hermes_config.rs, src-tauri/src/codex_config.rs, src-tauri/src/prompt_files.rs, src-tauri/src/services/omo.rs, src-tauri/src/app_config.rs, src-tauri/src/app_store.rs, src-tauri/src/claude_desktop_config.rs, src-tauri/src/claude_plugin.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1869 ms

### Q39 (symbol_location, difficulty 2)
- Query: `delete_profile` 函数的实现位置？
- Expected: src-tauri/src/commands/profile.rs
- Top-10: src-tauri/src/database/dao/profiles.rs, src-tauri/src/commands/profile.rs, src/lib/query/profiles.ts, src/lib/api/profiles.ts, src-tauri/src/services/profile.rs, src/components/profiles/ProfileManageDialog.tsx, src-tauri/src/services/provider/mod.rs, src-tauri/src/services/provider/pi.rs, src-tauri/src/session_manager/mod.rs, src-tauri/src/commands/provider.rs
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 1467 ms

### Q40 (symbol_location, difficulty 2)
- Query: `enable_prompt` 函数在哪里定义？
- Expected: src-tauri/src/commands/prompt.rs
- Top-10: src-tauri/src/commands/prompt.rs, src-tauri/src/services/prompt.rs, src/hooks/usePromptActions.ts, src-tauri/src/prompt.rs, src/lib/api/prompts.ts, src-tauri/src/deeplink/prompt.rs, src/components/prompts/PromptPanel.tsx, src/components/prompts/PiPromptPanel.tsx, src/components/prompts/PromptLibrary.tsx, src/components/prompts/PromptListItem.tsx
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1837 ms

### Q41 (call_chain, difficulty 3)
- Query: 前端如何调用后端的 `add_provider` 命令？
- Expected: src/lib/api/providers.ts, src-tauri/src/commands/provider.rs
- Top-10: src/lib/api/providers.ts, src-tauri/src/commands/provider.rs, src/hooks/useProviderActions.ts, src/lib/query/mutations.ts, src-tauri/src/services/provider/mod.rs, src/components/providers/AddProviderDialog.tsx, src-tauri/src/lib.rs, src-tauri/src/deeplink/provider.rs, src/App.tsx, src/components/universal/UniversalProviderFormModal.tsx
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1514 ms

### Q42 (call_chain, difficulty 3)
- Query: `auth_start_login` 的完整调用链：前端 → Tauri → Rust
- Expected: src/lib/api/auth.ts, src-tauri/src/lib.rs, src-tauri/src/commands/auth.rs
- Top-10: src-tauri/src/commands/auth.rs, src-tauri/src/commands/codex_oauth.rs, src/lib/api/auth.ts, src-tauri/src/lib.rs, src-tauri/src/proxy/providers/xai_oauth_auth.rs, src-tauri/src/proxy/forwarder.rs, src-tauri/src/proxy/handlers.rs, src-tauri/src/commands/copilot.rs, src-tauri/src/proxy/providers/codex_oauth_auth.rs, src-tauri/src/services/subscription_grok.rs
- Top-1: 1 | nDCG@10: 0.776 | Points: 1.78 / 2
- Invalid numbered lines: 0
- Elapsed: 1441 ms

### Q43 (call_chain, difficulty 3)
- Query: `copilot_get_models` 的调用路径是什么？
- Expected: src/lib/api/copilot.ts, src-tauri/src/lib.rs, src-tauri/src/commands/copilot.rs
- Top-10: src/components/providers/forms/ClaudeFormFields.tsx, src-tauri/src/commands/copilot.rs, src-tauri/src/proxy/providers/copilot_auth.rs, src-tauri/src/proxy/forwarder.rs, src/lib/api/model-fetch.ts, src-tauri/src/proxy/providers/copilot_model_map.rs, src-tauri/src/commands/model_fetch.rs, src/lib/api/copilot.ts, src/config/claudeProviderPresets.ts, src-tauri/src/services/model_fetch.rs
- Top-1: 0 | nDCG@10: 0.403 | Points: 0.40 / 2
- Invalid numbered lines: 0
- Elapsed: 1533 ms

### Q44 (call_chain, difficulty 3)
- Query: `check_for_updates` 是如何从 UI 触发的？
- Expected: src/lib/api/settings.ts, src-tauri/src/commands/misc.rs
- Top-10: src/components/settings/AboutSection.tsx, src/lib/updater.ts, src/components/skills/UnifiedSkillsPanel.tsx, src/contexts/UpdateContext.tsx, src/App.tsx, src/components/DatabaseUpgrade.tsx, src-tauri/src/commands/settings.rs, src/components/UpdateBadge.tsx, src-tauri/src/commands/misc.rs, src-tauri/src/tray.rs
- Top-1: 0 | nDCG@10: 0.114 | Points: 0.11 / 2
- Invalid numbered lines: 0
- Elapsed: 1857 ms

### Q45 (call_chain, difficulty 3)
- Query: `get_app_config_path` 的前后端调用关系？
- Expected: src/lib/api/settings.ts, src-tauri/src/commands/config.rs
- Top-10: src-tauri/src/commands/config.rs, src-tauri/src/config.rs, src-tauri/src/app_config.rs, src-tauri/src/app_store.rs, src-tauri/src/commands/mcp.rs, src-tauri/src/commands/settings.rs, src/lib/api/config.ts, src/lib/api/settings.ts, src-tauri/src/commands/proxy.rs, src-tauri/src/hermes_config.rs
- Top-1: 1 | nDCG@10: 0.620 | Points: 1.62 / 2
- Invalid numbered lines: 0
- Elapsed: 1841 ms

### Q46 (call_chain, difficulty 3)
- Query: `delete_profile` 的完整执行路径？
- Expected: src/components/profiles/ProfileManageDialog.tsx, src/lib/api/profiles.ts, src-tauri/src/commands/profile.rs
- Top-10: src-tauri/src/commands/profile.rs, src/lib/query/profiles.ts, src/lib/api/profiles.ts, src-tauri/src/services/profile.rs, src-tauri/src/database/dao/profiles.rs, src/components/profiles/ProfileManageDialog.tsx, src-tauri/src/services/provider/mod.rs, src-tauri/src/session_manager/mod.rs, src-tauri/src/services/provider/pi.rs, src-tauri/src/tray.rs
- Top-1: 1 | nDCG@10: 0.707 | Points: 1.71 / 2
- Invalid numbered lines: 0
- Elapsed: 1841 ms

### Q47 (call_chain, difficulty 3)
- Query: `enable_prompt` 的调用链？
- Expected: src/components/prompts/PromptToggle.tsx, src/lib/api/prompts.ts, src-tauri/src/commands/prompt.rs
- Top-10: src-tauri/src/services/prompt.rs, src/hooks/usePromptActions.ts, src-tauri/src/commands/prompt.rs, src-tauri/src/deeplink/prompt.rs, src/components/prompts/PromptPanel.tsx, src-tauri/src/prompt.rs, src/components/prompts/PiPromptPanel.tsx, src/lib/api/prompts.ts, src-tauri/src/app_config.rs, src-tauri/src/deeplink/tests.rs
- Top-1: 0 | nDCG@10: 0.260 | Points: 0.26 / 2
- Invalid numbered lines: 0
- Elapsed: 1880 ms

### Q48 (call_chain, difficulty 3)
- Query: `auth_poll_for_account` 如何被前端使用？
- Expected: src/components/providers/forms/hooks/useManagedAuth.ts, src/lib/api/auth.ts, src-tauri/src/commands/auth.rs
- Top-10: src-tauri/src/commands/auth.rs, src/lib/api/auth.ts, src/components/providers/forms/hooks/useManagedAuth.ts, src-tauri/src/commands/copilot.rs, src/components/providers/forms/CopilotAuthSection.tsx, src-tauri/src/proxy/providers/xai_oauth_auth.rs, src/components/providers/forms/XaiOAuthSection.tsx, src/components/providers/forms/CodexOAuthSection.tsx, src-tauri/src/proxy/providers/codex_oauth_auth.rs, src-tauri/src/proxy/providers/copilot_auth.rs
- Top-1: 1 | nDCG@10: 0.840 | Points: 1.84 / 2
- Invalid numbered lines: 0
- Elapsed: 1524 ms

### Q49 (call_chain, difficulty 3)
- Query: `copilot_logout` 的完整流程？
- Expected: src/lib/api/copilot.ts, src-tauri/src/commands/copilot.rs
- Top-10: src-tauri/src/commands/copilot.rs, src-tauri/src/commands/auth.rs, src/lib/api/copilot.ts, src-tauri/src/proxy/providers/copilot_auth.rs, src/components/providers/forms/CopilotAuthSection.tsx, src/lib/api/auth.ts, src-tauri/src/codex_config.rs, src/components/providers/forms/CodexOAuthSection.tsx, src-tauri/src/proxy/forwarder.rs, src/components/providers/forms/hooks/useManagedAuth.ts
- Top-1: 1 | nDCG@10: 0.760 | Points: 1.76 / 2
- Invalid numbered lines: 0
- Elapsed: 1855 ms

### Q50 (call_chain, difficulty 3)
- Query: `check_env_conflicts` 的调用链？
- Expected: src/App.tsx, src/lib/api/env.ts, src-tauri/src/commands/env.rs
- Top-10: src/lib/api/env.ts, src-tauri/src/services/env_checker.rs, src/App.tsx, src-tauri/src/commands/env.rs, src/components/env/EnvWarningBanner.tsx, src-tauri/src/commands/misc.rs, src-tauri/src/app_config.rs, src/types/env.ts, src/components/settings/AboutSection.tsx, src-tauri/src/deeplink/provider.rs
- Top-1: 1 | nDCG@10: 0.776 | Points: 1.78 / 2
- Invalid numbered lines: 0
- Elapsed: 1549 ms

### Q51 (file_exact_match, difficulty 1)
- Query: 锁定 Rust 编译器版本和组件的文件是哪个？
- Expected: rust-toolchain.toml
- Top-10: rust-toolchain.toml, src-tauri/Cargo.toml, src-tauri/src/lib.rs, src-tauri/src/pi_config/mod.rs, src-tauri/src/codex_config.rs, src-tauri/src/hermes_config.rs, src-tauri/src/openclaw_config.rs, src-tauri/build.rs, src-tauri/src/config.rs, src-tauri/src/app_config.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 2022 ms

### Q52 (file_exact_match, difficulty 1)
- Query: pnpm monorepo 的工作区定义文件在哪里？
- Expected: pnpm-workspace.yaml
- Top-10: pnpm-workspace.yaml, pnpm-lock.yaml, src/components/workspace/WorkspaceFilesPanel.tsx, src/lib/api/workspace.ts, src-tauri/src/commands/workspace.rs, docs/user-manual/ja/3-extensions/3.5-workspace.md, docs/user-manual/en/3-extensions/3.5-workspace.md, docs/user-manual/zh/3-extensions/3.5-workspace.md, .github/workflows/release.yml, src/components/workspace/WorkspaceFileEditor.tsx
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1612 ms

### Q53 (file_exact_match, difficulty 2)
- Query: shadcn/ui 组件库的配置文件是哪个？
- Expected: components.json
- Top-10: tailwind.config.cjs, src/lib/api/config.ts, src/components/providers/forms/CommonConfigEditor.tsx, src/components/providers/forms/hooks/useCommonConfigSnippet.ts, src/components/providers/forms/hooks/useCodexCommonConfig.ts, src/config/appConfig.tsx, src/components/providers/forms/CodexConfigSections.tsx, src/components/providers/forms/CodexConfigEditor.tsx, src/components/ui/card.tsx, src/components/providers/forms/CodexCommonConfigModal.tsx
- Top-1: 0 | nDCG@10: 0.000 | Points: 0.00 / 2
- Invalid numbered lines: 0
- Elapsed: 898 ms

### Q54 (file_exact_match, difficulty 1)
- Query: 声明项目所用 Node.js 版本的文件在哪里？
- Expected: .node-version
- Top-10: .node-version, tsconfig.node.json, pnpm-lock.yaml, pnpm-workspace.yaml, scripts/generate-download-manifest.mjs, src/lib/version.ts, package.json, .github/dependabot.yml, src/lib/version.test.ts, scripts/rewrite-updater-manifest.mjs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 2063 ms

### Q55 (file_exact_match, difficulty 2)
- Query: Flatpak 打包的应用清单文件在哪里？
- Expected: flatpak/com.ccswitch.desktop.yml
- Top-10: flatpak/README.md, flatpak/com.ccswitch.desktop.yml, flatpak/com.ccswitch.desktop.metainfo.xml, flatpak/com.ccswitch.desktop.desktop, scripts/generate-download-manifest.mjs, scripts/rewrite-updater-manifest.mjs, src-tauri/common-controls.manifest, src-tauri/src/app_config.rs, tests/components/ProxyTabContent.apps.test.ts, src-tauri/src/commands/plugin.rs
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 2027 ms

### Q56 (file_exact_match, difficulty 2)
- Query: 前端单元测试框架 vitest 的配置文件是哪个？
- Expected: vitest.config.ts
- Top-10: vitest.config.ts, vite.config.ts, tests/setupTests.ts, src/vite-env.d.ts, tests/hooks/useCommonConfigSave.test.tsx, tests/hooks/useSettings.test.tsx, tests/components/GlobalProxySettings.test.tsx, tests/config/appConfig.test.tsx, tests/components/CommonConfigModalBehavior.test.tsx, tests/components/CommonConfigEditor.test.tsx
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1988 ms

### Q57 (file_exact_match, difficulty 1)
- Query: 记录版本发布变更历史的文件在哪里？
- Expected: CHANGELOG.md
- Top-10: CHANGELOG.md, docs/release-notes/v3.16.0-ja.md, docs/release-notes/v3.13.0-en.md, docs/release-notes/v3.16.4-ja.md, docs/release-notes/v3.16.2-ja.md, docs/release-notes/v3.12.0-ja.md, docs/release-notes/v3.14.0-ja.md, docs/release-notes/v3.13.0-ja.md, docs/release-notes/v3.11.0-ja.md, docs/release-notes/v3.12.1-ja.md
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 529 ms

### Q58 (configuration_lookup, difficulty 1)
- Query: PostCSS 的构建配置文件在哪里？
- Expected: postcss.config.cjs
- Top-10: postcss.config.cjs, tailwind.config.cjs, pnpm-workspace.yaml, vite.config.ts, src/lib/api/config.ts, docs/user-manual/zh/5-faq/5.1-config-files.md, src/utils/grokBuildConfig.ts, src/config/grokBuildProviderPresets.ts, tsconfig.node.json, src/config/piProviderPresets.ts
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1700 ms

### Q59 (configuration_lookup, difficulty 3)
- Query: Windows 平台专属的 Tauri 窗口配置覆盖文件是哪个？
- Expected: src-tauri/tauri.windows.conf.json
- Top-10: src-tauri/tauri.windows.conf.json, src-tauri/tauri.conf.json, src-tauri/capabilities/default.json, src-tauri/common-controls.manifest, src/components/settings/WindowSettings.tsx, src-tauri/src/settings.rs, src-tauri/src/config.rs, src-tauri/src/commands/settings.rs, src-tauri/src/app_config.rs, src-tauri/Cargo.toml
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1999 ms

### Q60 (configuration_lookup, difficulty 1)
- Query: 英文界面语言包文件在哪里？
- Expected: src/i18n/locales/en.json
- Top-10: src/i18n/index.ts, src/i18n/locales/en.json, tests/config/managementListLocales.test.ts, src/components/settings/LanguageSettings.tsx, src/i18n/locales/zh.json, src/i18n/locales/zh-TW.json, docs/user-manual/en/1-getting-started/1.3-interface.md, src/i18n/locales/ja.json, tests/config/toolManagementLocales.test.ts, tests/config/localeCoverage.test.ts
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 1973 ms

### Q61 (configuration_lookup, difficulty 3)
- Query: i18n 的初始化与语言切换配置在哪个文件？
- Expected: src/i18n/index.ts
- Top-10: src/i18n/index.ts, src/components/settings/LanguageSettings.tsx, src/i18n/locales/zh.json, tests/config/toolManagementLocales.test.ts, tests/config/managementListLocales.test.ts, src/i18n/locales/en.json, src/i18n/locales/ja.json, tests/config/localeCoverage.test.ts, src-tauri/src/app_config.rs, src/i18n/locales/zh-TW.json
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 2009 ms

### Q62 (configuration_lookup, difficulty 3)
- Query: 集中定义 Provider 类型等全局常量的配置文件是哪个？
- Expected: src/config/constants.ts
- Top-10: src/config/constants.ts, src/config/piProviderPresets.ts, src/config/universalProviderPresets.ts, src/components/providers/forms/ProviderForm.tsx, src/utils/providerConfigUtils.ts, src/config/geminiProviderPresets.ts, src/lib/api/providers.ts, src/config/codingPlanProviders.ts, src/components/providers/ProviderList.tsx, src/types.ts
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1652 ms

### Q63 (configuration_lookup, difficulty 1)
- Query: 应用级前端配置（appConfig）在哪个文件？
- Expected: src/config/appConfig.tsx
- Top-10: src-tauri/src/app_config.rs, src/config/appConfig.tsx, src/components/settings/AppVisibilitySettings.tsx, src-tauri/tests/app_config_load.rs, src/lib/api/config.ts, tests/config/appConfig.test.tsx, src-tauri/src/commands/config.rs, docs/user-manual/zh/5-faq/5.1-config-files.md, src/App.tsx, src-tauri/tauri.conf.json
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 592 ms

### Q64 (component_location, difficulty 2)
- Query: 在不同 AI 工具/应用之间切换的组件是哪个？
- Expected: src/components/AppSwitcher.tsx
- Top-10: src/components/AppSwitcher.tsx, src/App.tsx, src/components/profiles/ProfileSwitcher.tsx, README.md, src/components/settings/ProxyTabContent.tsx, src/components/providers/forms/CodexFormFields.tsx, src/components/universal/UniversalProviderFormModal.tsx, src/components/providers/ProviderActions.tsx, src-tauri/src/services/provider/mod.rs, src/components/settings/AboutSection.tsx
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1841 ms

### Q65 (component_location, difficulty 1)
- Query: 用于编辑 JSON 内容的组件在哪里？
- Expected: src/components/JsonEditor.tsx
- Top-10: src/components/JsonEditor.tsx, tests/components/JsonEditor.test.tsx, src/components/providers/forms/CommonConfigEditor.tsx, src/components/providers/forms/GeminiCommonConfigModal.tsx, src/components/providers/forms/CodexCommonConfigModal.tsx, tests/components/CommonConfigEditor.test.tsx, src/components/UsageScriptModal.tsx, src/components/providers/forms/CodexConfigEditor.tsx, src/components/providers/forms/GeminiConfigEditor.tsx, src/components/providers/forms/StructuredOptionsEditor.tsx
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 2008 ms

### Q66 (component_location, difficulty 1)
- Query: Markdown 编辑器组件是哪个？
- Expected: src/components/MarkdownEditor.tsx
- Top-10: src/components/MarkdownEditor.tsx, src/components/workspace/WorkspaceFileEditor.tsx, src/components/JsonEditor.tsx, src/components/prompts/PiNativePromptResources.tsx, src/components/workspace/DailyMemoryPanel.tsx, src/components/prompts/PromptFormPanel.tsx, src/components/hermes/HermesMemoryPanel.tsx, src/components/providers/forms/CodexCommonConfigModal.tsx, src/components/providers/forms/GeminiCommonConfigModal.tsx, src/components/mcp/McpFormModal.tsx
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1802 ms

### Q67 (component_location, difficulty 1)
- Query: 通用二次确认对话框组件在哪里？
- Expected: src/components/ConfirmDialog.tsx
- Top-10: src/components/ConfirmDialog.tsx, src/components/settings/ToolUpgradeConfirmDialog.tsx, tests/components/ConfirmDialog.test.tsx, src/components/DeepLinkImportDialog.tsx, src/components/ui/dialog.tsx, src/components/universal/UniversalProviderFormModal.tsx, src/components/FirstRunNoticeDialog.tsx, src/components/deeplink/PromptConfirmation.tsx, tests/components/SettingsDialog.test.tsx, src/components/providers/EditProviderDialog.tsx
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1617 ms

### Q68 (component_location, difficulty 2)
- Query: 提示用户数据库需要升级的组件是哪个？
- Expected: src/components/DatabaseUpgrade.tsx
- Top-10: src/components/DatabaseUpgrade.tsx, src-tauri/src/lib.rs, src-tauri/src/database/mod.rs, src-tauri/src/database/schema.rs, src-tauri/src/database/tests.rs, src/main.tsx, src/components/settings/ToolUpgradeConfirmDialog.tsx, src-tauri/src/commands/settings.rs, src/components/settings/WebdavSyncSection.tsx, src/i18n/locales/en.json
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1518 ms

### Q69 (component_location, difficulty 2)
- Query: 处理 DeepLink 导入的对话框组件在哪里？
- Expected: src/components/DeepLinkImportDialog.tsx
- Top-10: src/components/DeepLinkImportDialog.tsx, src/lib/api/deeplink.ts, src-tauri/src/commands/deeplink.rs, src-tauri/src/deeplink/prompt.rs, src-tauri/src/deeplink/provider.rs, src-tauri/src/lib.rs, src/App.tsx, src/components/deeplink/PromptConfirmation.tsx, src-tauri/src/deeplink/mod.rs, src/components/usage/ModelsDevPickerDialog.tsx
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1822 ms

### Q70 (api_usage, difficulty 3)
- Query: `useSettings` 这个 hook 在哪个首次运行提示组件里被调用？
- Expected: src/components/FirstRunNoticeDialog.tsx
- Top-10: src/components/FirstRunNoticeDialog.tsx, src/hooks/useSettings.ts, src/hooks/useSettingsForm.ts, src-tauri/src/lib.rs, src/hooks/useSettingsMetadata.ts, src/App.tsx, src/components/settings/SettingsPage.tsx, src/hooks/usePromptActions.ts, src/components/providers/forms/hooks/useCommonConfigSnippet.ts, src/hooks/useDirectorySettings.ts
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1469 ms

### Q71 (api_usage, difficulty 3)
- Query: `useBackupManager` 在哪个备份列表组件中被使用？
- Expected: src/components/settings/BackupListSection.tsx
- Top-10: src/hooks/useBackupManager.ts, src/components/settings/BackupListSection.tsx, src/components/settings/SettingsPage.tsx, src/components/skills/UnifiedSkillsPanel.tsx, src/components/settings/CodexAuthSettings.tsx, src/lib/api/settings.ts, src-tauri/src/database/backup.rs, src-tauri/src/commands/import_export.rs, src-tauri/src/commands/settings.rs, src/App.tsx
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 1875 ms

### Q72 (api_usage, difficulty 3)
- Query: `useDragSort` 拖拽排序在哪个 Provider 列表组件里被调用？
- Expected: src/components/providers/ProviderList.tsx
- Top-10: src/hooks/useDragSort.ts, src/components/providers/ProviderList.tsx, src/components/providers/ProviderCard.tsx, src/components/providers/forms/ProviderPresetSelector.tsx, src/App.tsx, src/lib/query/queries.ts, src/components/universal/UniversalProviderPanel.tsx, src/components/usage/ModelsDevAutoSyncPanel.tsx, src/components/universal/UniversalProviderCard.tsx, src/lib/api/providers.ts
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 1802 ms

### Q73 (api_usage, difficulty 3)
- Query: `useSessionSearch` 在哪个会话管理页面组件中被使用？
- Expected: src/components/sessions/SessionManagerPage.tsx
- Top-10: src/hooks/useSessionSearch.ts, src/components/sessions/SessionManagerPage.tsx, src/components/sessions/SessionItem.tsx, src/App.tsx, src/components/providers/forms/ProviderPresetSelector.tsx, src/components/mcp/UnifiedMcpPanel.tsx, src/components/common/ManagementListSearch.tsx, src/components/workspace/DailyMemoryPanel.tsx, src/components/sessions/SessionToc.tsx, src/components/prompts/PiNativePromptResources.tsx
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 1836 ms

### Q74 (api_usage, difficulty 2)
- Query: 前端解析 DeepLink（`parse_deeplink`）所调用的 API 封装模块是哪个？
- Expected: src/lib/api/deeplink.ts
- Top-10: src/lib/api/deeplink.ts, src-tauri/src/commands/deeplink.rs, deplink.html, src-tauri/src/deeplink/parser.rs, src-tauri/src/lib.rs, src-tauri/src/deeplink/mod.rs, src/components/DeepLinkImportDialog.tsx, src/utils/deepLinkConfigPreview.ts, src-tauri/src/deeplink/tests.rs, src-tauri/src/deeplink/provider.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1837 ms

### Q75 (api_usage, difficulty 2)
- Query: 前端读取 omo 本地配置（`read_omo_local_file`）调用的 API 模块是哪个？
- Expected: src/lib/api/omo.ts
- Top-10: src/lib/api/omo.ts, src-tauri/src/commands/omo.rs, src-tauri/src/services/omo.rs, src/lib/query/omo.ts, src-tauri/src/lib.rs, src/types/omo.ts, src/i18n/locales/en.json, src-tauri/src/codex_config.rs, src-tauri/src/pi_config/mod.rs, src/lib/api/config.ts
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1853 ms

### Q76 (semantic_feature, difficulty 2)
- Query: 对 Provider 端点做连通测速的功能在哪里实现？
- Expected: src-tauri/src/services/speedtest.rs
- Top-10: src/components/providers/forms/EndpointSpeedTest.tsx, src-tauri/src/commands/stream_check.rs, src/lib/api/connectivity-check.ts, src-tauri/src/services/stream_check.rs, src/components/providers/ProviderCard.tsx, src/components/providers/ProviderList.tsx, src/components/providers/forms/GrokBuildProviderForm.tsx, src/components/providers/forms/hooks/useSpeedTestEndpoints.ts, src-tauri/src/services/speedtest.rs, src/hooks/useStreamCheck.ts
- Top-1: 0 | nDCG@10: 0.301 | Points: 0.30 / 2
- Invalid numbered lines: 0
- Elapsed: 1825 ms

### Q77 (semantic_feature, difficulty 3)
- Query: 托盘展示用的进程内写穿式用量缓存在哪里实现？
- Expected: src-tauri/src/services/usage_cache.rs
- Top-10: src-tauri/src/services/usage_cache.rs, src-tauri/src/tray.rs, src-tauri/src/proxy/providers/transform.rs, src-tauri/src/lib.rs, src/hooks/useUsageCacheBridge.ts, src-tauri/src/usage_events.rs, src/types/usage.ts, src-tauri/src/proxy/usage/parser.rs, src/components/usage/UsageHero.tsx, src-tauri/src/services/sql_helpers.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1787 ms

### Q78 (semantic_feature, difficulty 2)
- Query: 模型定价信息的结构与处理逻辑在哪里？
- Expected: src-tauri/src/services/model_pricing.rs
- Top-10: src-tauri/src/services/model_pricing.rs, src-tauri/src/proxy/usage/logger.rs, src-tauri/src/services/usage_stats.rs, src-tauri/src/commands/usage.rs, src-tauri/src/database/schema.rs, src/components/usage/PricingConfigPanel.tsx, src/lib/modelsDevPricing.ts, src/components/usage/ModelsDevPickerDialog.tsx, src/components/usage/PricingEditModal.tsx, src-tauri/src/proxy/usage/calculator.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1843 ms

### Q79 (semantic_feature, difficulty 3)
- Query: 跨 DAO 共享的用量聚合 SQL 片段辅助函数在哪里？
- Expected: src-tauri/src/services/sql_helpers.rs
- Top-10: src-tauri/src/database/dao/usage_rollup.rs, src-tauri/src/services/sql_helpers.rs, src-tauri/src/services/usage_stats.rs, src/lib/query/usage.ts, src-tauri/src/database/dao/mod.rs, src-tauri/src/database/dao/proxy.rs, docs/user-manual/en/2-providers/2.5-usage-query.md, docs/user-manual/zh/2-providers/2.5-usage-query.md, docs/user-manual/ja/2-providers/2.5-usage-query.md, src/lib/api/usage.ts
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 1592 ms

### Q80 (error_handling, difficulty 2)
- Query: 代理层的错误类型定义在哪个文件？
- Expected: src-tauri/src/proxy/error.rs
- Top-10: src-tauri/src/proxy/error.rs, src-tauri/src/proxy/error_mapper.rs, src/types/proxy.ts, src-tauri/src/proxy/types.rs, src-tauri/src/database/dao/proxy.rs, src-tauri/src/commands/proxy.rs, src-tauri/src/error.rs, src/components/proxy/index.ts, src/utils/errorUtils.ts, src/lib/query/proxy.ts
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 2000 ms

### Q81 (error_handling, difficulty 3)
- Query: 把上游服务错误映射成统一对外响应的模块是哪个？
- Expected: src-tauri/src/proxy/error_mapper.rs
- Top-10: src-tauri/src/proxy/error.rs, src-tauri/src/proxy/handlers.rs, src-tauri/src/proxy/error_mapper.rs, src-tauri/src/proxy/providers/transform_codex_chat.rs, src-tauri/src/proxy/forwarder.rs, src-tauri/src/proxy/providers/streaming_responses.rs, src/utils/errorUtils.ts, src-tauri/src/proxy/providers/transform_responses.rs, src/lib/errors/skillErrorParser.ts, src-tauri/src/services/coding_plan.rs
- Top-1: 0 | nDCG@10: 0.500 | Points: 0.50 / 2
- Invalid numbered lines: 0
- Elapsed: 1468 ms

### Q82 (error_handling, difficulty 2)
- Query: 技能安装失败时的错误解析逻辑在哪里？
- Expected: src/lib/errors/skillErrorParser.ts
- Top-10: src/components/skills/SkillsPage.tsx, src/lib/errors/skillErrorParser.ts, src-tauri/src/services/skill.rs, src/components/skills/UnifiedSkillsPanel.tsx, src-tauri/src/commands/skill.rs, src/hooks/useSkills.ts, src/lib/api/skills.ts, src/components/settings/AboutSection.tsx, src-tauri/src/database/dao/skills.rs, src/i18n/locales/zh.json
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 1463 ms

### Q83 (error_handling, difficulty 3)
- Query: 代理请求失败时自动切换到备用 Provider 的故障转移逻辑在哪里？
- Expected: src-tauri/src/proxy/failover_switch.rs
- Top-10: src-tauri/src/proxy/forwarder.rs, src-tauri/src/proxy/provider_router.rs, src-tauri/src/proxy/failover_switch.rs, src-tauri/src/commands/proxy.rs, src-tauri/src/proxy/handler_context.rs, src-tauri/src/proxy/mod.rs, src-tauri/src/commands/failover.rs, src-tauri/src/services/proxy.rs, src/lib/api/failover.ts, src-tauri/src/services/provider/mod.rs
- Top-1: 0 | nDCG@10: 0.500 | Points: 0.50 / 2
- Invalid numbered lines: 0
- Elapsed: 1906 ms

### Q84 (error_handling, difficulty 2)
- Query: 管理故障转移队列的前端组件是哪个？
- Expected: src/components/proxy/FailoverQueueManager.tsx
- Top-10: src/components/proxy/FailoverQueueManager.tsx, src/lib/api/failover.ts, src-tauri/src/commands/failover.rs, src-tauri/src/database/dao/failover.rs, src/components/proxy/ProxyPanel.tsx, src-tauri/src/proxy/provider_router.rs, src/components/providers/ProviderList.tsx, src/lib/query/failover.ts, src-tauri/src/commands/proxy.rs, src-tauri/src/proxy/failover_switch.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1516 ms

### Q85 (error_handling, difficulty 3)
- Query: 检测环境变量冲突（哪些变量会相互干扰）的服务在哪里？
- Expected: src-tauri/src/services/env_checker.rs
- Top-10: src-tauri/src/services/env_checker.rs, docs/user-manual/en/5-faq/5.4-env-conflict.md, docs/user-manual/zh/5-faq/5.4-env-conflict.md, docs/user-manual/ja/5-faq/5.4-env-conflict.md, src/lib/api/env.ts, src-tauri/src/commands/env.rs, src/types/env.ts, src-tauri/src/services/env_manager.rs, src/components/env/EnvWarningBanner.tsx, src-tauri/src/services/webdav_auto_sync.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1618 ms

### Q86 (error_handling, difficulty 2)
- Query: 代理转发过程中的用量日志记录在哪里？
- Expected: src-tauri/src/proxy/usage/logger.rs
- Top-10: docs/user-manual/zh/4-proxy/4.4-usage.md, src-tauri/src/proxy/usage/logger.rs, docs/user-manual/ja/4-proxy/4.4-usage.md, docs/user-manual/en/4-proxy/4.4-usage.md, src-tauri/src/proxy/forwarder.rs, src-tauri/src/proxy/log_codes.rs, docs/user-manual/zh/4-proxy/4.1-service.md, docs/user-manual/ja/4-proxy/4.1-service.md, docs/user-manual/en/4-proxy/4.1-service.md, src/components/usage/RequestLogTable.tsx
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 1645 ms

### Q87 (architecture_understanding, difficulty 3)
- Query: 后端所有 Tauri 命令模块的统一聚合入口是哪个文件？
- Expected: src-tauri/src/commands/mod.rs
- Top-10: src-tauri/src/commands/mod.rs, src-tauri/src/commands/provider.rs, src-tauri/src/commands/misc.rs, src-tauri/src/commands/import_export.rs, src-tauri/src/commands/lightweight.rs, src-tauri/src/commands/prompt.rs, src-tauri/src/commands/config.rs, src-tauri/src/commands/proxy.rs, src-tauri/src/commands/session_manager.rs, src-tauri/src/commands/mcp.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1995 ms

### Q88 (architecture_understanding, difficulty 2)
- Query: 前端 React 应用的挂载入口文件是哪个？
- Expected: src/main.tsx
- Top-10: src/main.tsx, src/components/FrontendErrorBoundary.tsx, src/App.tsx, src/config/appConfig.tsx, tests/components/FrontendErrorBoundary.test.tsx, tests/integration/App.test.tsx, src/components/AppSwitcher.tsx, src/components/usage/UsageHero.tsx, src/components/UsageFooter.tsx, src/components/UsageScriptModal.tsx
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 2016 ms

### Q89 (architecture_understanding, difficulty 3)
- Query: SQLite 数据持久化模块的整体组织入口在哪里？
- Expected: src-tauri/src/database/mod.rs
- Top-10: src-tauri/src/database/mod.rs, src-tauri/src/codex_state_db.rs, src-tauri/src/database/backup.rs, src-tauri/src/database/dao/mod.rs, src-tauri/src/database/migration.rs, src-tauri/src/database/schema.rs, src-tauri/src/database/tests.rs, src-tauri/src/database/dao/profiles.rs, src-tauri/src/database/dao/mcp.rs, src-tauri/src/database/dao/providers.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1698 ms

### Q90 (architecture_understanding, difficulty 3)
- Query: 代理服务器模块的整体结构入口是哪个文件？
- Expected: src-tauri/src/proxy/mod.rs
- Top-10: src-tauri/src/proxy/mod.rs, src-tauri/src/services/proxy.rs, src-tauri/src/proxy/server.rs, docs/user-manual/zh/4-proxy/4.1-service.md, src/lib/api/proxy.ts, src/components/proxy/index.ts, src-tauri/src/commands/proxy.rs, src/components/proxy/ProxyPanel.tsx, docs/user-manual/en/4-proxy/4.1-service.md, src-tauri/src/proxy/providers/mod.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 2005 ms

### Q91 (architecture_understanding, difficulty 3)
- Query: 多端配置同步协议的设计与实现在哪里？
- Expected: src-tauri/src/services/sync_protocol.rs
- Top-10: src-tauri/src/services/sync_protocol.rs, src-tauri/src/mcp/hermes.rs, src-tauri/src/mcp/gemini.rs, src-tauri/src/mcp/mod.rs, src-tauri/src/services/config.rs, src-tauri/src/mcp/claude.rs, src-tauri/src/services/mcp.rs, src-tauri/src/settings.rs, src-tauri/src/mcp/opencode.rs, src-tauri/src/mcp/codex.rs
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1809 ms

### Q92 (architecture_understanding, difficulty 2)
- Query: 应用全局运行时状态的存储在哪个文件？
- Expected: src-tauri/src/app_store.rs
- Top-10: src-tauri/src/store.rs, tests/msw/state.ts, src-tauri/src/app_store.rs, src/components/providers/forms/hooks/useGeminiConfigState.ts, src-tauri/src/services/pi_state.rs, src-tauri/src/init_status.rs, src/components/providers/forms/hooks/useCodexConfigState.ts, src-tauri/src/app_config.rs, src/components/providers/forms/hooks/useBaseUrlState.ts, src-tauri/src/services/session_usage_pi.rs
- Top-1: 0 | nDCG@10: 0.500 | Points: 0.50 / 2
- Invalid numbered lines: 0
- Elapsed: 1995 ms

### Q93 (architecture_understanding, difficulty 2)
- Query: 应用核心配置结构体的定义在哪个文件？
- Expected: src-tauri/src/app_config.rs
- Top-10: src-tauri/src/app_config.rs, src-tauri/src/proxy/handler_config.rs, src-tauri/tests/app_config_load.rs, src/lib/api/config.ts, src-tauri/src/commands/config.rs, src-tauri/src/config.rs, src-tauri/src/services/config.rs, src-tauri/src/gemini_config.rs, docs/user-manual/zh/5-faq/5.1-config-files.md, src/components/providers/forms/hooks/useCodexCommonConfig.ts
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1701 ms

### Q94 (cross_language, difficulty 2)
- Query: Profile 配置档的增删改查在前端和后端的对应实现分别在哪里？
- Expected: src/lib/api/profiles.ts, src-tauri/src/commands/profile.rs
- Top-10: src/lib/api/profiles.ts, src-tauri/src/commands/profile.rs, src-tauri/src/services/profile.rs, src/components/profiles/ProfileSwitcher.tsx, src/lib/query/profiles.ts, src/components/profiles/scope.ts, src/components/profiles/ProfileManageDialog.tsx, src/components/settings/WebdavSyncSection.tsx, src-tauri/src/database/dao/profiles.rs, src/components/openclaw/ToolsPanel.tsx
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 1471 ms

### Q95 (cross_language, difficulty 2)
- Query: 订阅配额查询（`get_subscription_quota`）的前后端对应文件是？
- Expected: src/lib/api/subscription.ts, src-tauri/src/commands/subscription.rs
- Top-10: src-tauri/src/commands/subscription.rs, src-tauri/src/services/subscription.rs, src/lib/api/subscription.ts, src/lib/query/subscription.ts, src/components/SubscriptionQuotaFooter.tsx, src-tauri/src/commands/coding_plan.rs, src-tauri/src/commands/codex_oauth.rs, src-tauri/src/services/coding_plan.rs, src-tauri/src/commands/provider.rs, src-tauri/src/commands/xai_oauth.rs
- Top-1: 1 | nDCG@10: 0.760 | Points: 1.76 / 2
- Invalid numbered lines: 0
- Elapsed: 1836 ms

### Q96 (cross_language, difficulty 2)
- Query: 故障转移队列（`get_failover_queue`）的前后端对应实现在哪里？
- Expected: src/lib/api/failover.ts, src-tauri/src/commands/failover.rs
- Top-10: src-tauri/src/commands/failover.rs, src-tauri/src/database/dao/failover.rs, src/components/proxy/FailoverQueueManager.tsx, src/lib/api/failover.ts, src-tauri/src/proxy/provider_router.rs, src/lib/query/failover.ts, src/components/proxy/ProxyPanel.tsx, src/components/providers/ProviderList.tsx, src-tauri/src/commands/proxy.rs, src-tauri/src/tray.rs
- Top-1: 1 | nDCG@10: 0.707 | Points: 1.71 / 2
- Invalid numbered lines: 0
- Elapsed: 1512 ms

### Q97 (cross_language, difficulty 2)
- Query: 用量汇总（`get_usage_summary`）的前后端对应文件是？
- Expected: src/lib/api/usage.ts, src-tauri/src/commands/usage.rs
- Top-10: src-tauri/src/commands/usage.rs, src-tauri/src/services/usage_stats.rs, src/components/usage/UsageHero.tsx, src/lib/api/usage.ts, src/lib/query/usage.ts, src/types/usage.ts, src/components/UsageFooter.tsx, src/components/usage/UsageDashboard.tsx, src/components/UsageScriptModal.tsx, deplink.html
- Top-1: 1 | nDCG@10: 0.707 | Points: 1.71 / 2
- Invalid numbered lines: 0
- Elapsed: 1837 ms

### Q98 (cross_language, difficulty 3)
- Query: 技能管理（`get_installed_skills`）的前后端对应实现在哪里？
- Expected: src/lib/api/skills.ts, src-tauri/src/commands/skill.rs
- Top-10: src-tauri/src/commands/skill.rs, src/lib/api/skills.ts, src/components/skills/UnifiedSkillsPanel.tsx, src-tauri/src/services/skill.rs, src-tauri/src/database/dao/skills.rs, src/components/skills/SkillsPage.tsx, src-tauri/src/lib.rs, src/hooks/useSkills.ts, src-tauri/src/app_config.rs, src/i18n/locales/en.json
- Top-1: 1 | nDCG@10: 0.860 | Points: 1.86 / 2
- Invalid numbered lines: 0
- Elapsed: 1811 ms

### Q99 (cross_language, difficulty 3)
- Query: 会话管理（`list_sessions`）的前后端对应文件是？
- Expected: src/lib/api/sessions.ts, src-tauri/src/commands/session_manager.rs
- Top-10: src-tauri/src/commands/session_manager.rs, src/components/sessions/SessionManagerPage.tsx, src/lib/api/sessions.ts, src/App.tsx, src/components/sessions/SessionItem.tsx, src-tauri/src/session_manager/mod.rs, src-tauri/src/session_manager/providers/grokbuild.rs, src-tauri/src/services/session_usage_opencode.rs, src-tauri/src/session_manager/providers/opencode.rs, src/i18n/locales/en.json
- Top-1: 1 | nDCG@10: 0.760 | Points: 1.76 / 2
- Invalid numbered lines: 0
- Elapsed: 1454 ms

### Q100 (cross_language, difficulty 3)
- Query: 流式连通检测（`stream_check_provider`）的前后端对应实现在哪里？
- Expected: src/lib/api/connectivity-check.ts, src-tauri/src/commands/stream_check.rs
- Top-10: src-tauri/src/commands/stream_check.rs, src/lib/api/connectivity-check.ts, src/hooks/useStreamCheck.ts, src-tauri/src/services/stream_check.rs, src/components/providers/ProviderList.tsx, src/components/usage/ConnectivityCheckConfigPanel.tsx, src/components/providers/ProviderCard.tsx, src-tauri/src/proxy/providers/streaming.rs, src-tauri/src/database/schema.rs, src-tauri/src/proxy/forwarder.rs
- Top-1: 1 | nDCG@10: 0.860 | Points: 1.86 / 2
- Invalid numbered lines: 0
- Elapsed: 1834 ms
