# 开发说明与仓库契约

## 工具链基线

- **Rust**：`rustc 1.100+`，需已安装 `wasm32-unknown-unknown` target（`.cargo/config.toml` 已固定启用 `+simd128`）。
- **Node.js**：`Node 24+` / `npm 11+`（仅使用 `vite` 与 `typescript` 两个 devDependencies，零运行时依赖）。
- **可选优化器**：若本机安装 Binaryen `wasm-opt`，`scripts/build-wasm.sh` 会自动执行 `wasm-opt -O3 --enable-simd`；未安装时直接产出 `~35 KB` gzip 原生优化 WASM。

## 统一门禁入口：`scripts/check.mjs`

```bash
node scripts/check.mjs quick    # Rust workspace test + TypeScript typecheck
node scripts/check.mjs full     # quick + WASM SIMD128 build + sim-cli replay/sweep + Vite build
node scripts/check.mjs release  # full + itch.io ZIP packaging + bundle size verification
```

## 仓库目录地图

```text
25.Latticebreak/
├── VERSION                         # 单一版本号真相源
├── AGENTS.md                       # 仓库契约、硬不变量与多 Agent 分工红线
├── STATUS.md / ROADMAP.md / CHANGELOG.md / README.md
├── Cargo.toml                      # Workspace: sim-core, sim-wasm, sim-cli
├── .cargo/config.toml              # wasm32-unknown-unknown +simd128
├── crates/
│   ├── sim-core/                   # 纯确定性、零外部依赖 Rust 仿真核
│   ├── sim-wasm/                   # 零拷贝原始 extern "C" WASM FFI 桥
│   └── sim-cli/                    # 原生多核无头回放/蒙特卡洛压测 CLI
├── web/                            # Vite + TS + WebGL2 + Web Audio 前端
│   ├── public/wasm/                # 构建产物（.gitignore 忽略）
│   ├── public/art/                 # 可选 CPA 商店/标题美术资源槽位
│   └── src/
│       ├── wasmBridge.ts           # 零拷贝线性内存视图（与 protocol.rs 严格对齐）
│       ├── input.ts                # 键鼠/手柄输入 + 自动/手动瞄准无缝切换
│       ├── renderer/               # 5-Pass WebGL2（晶格/SDF/Dual-Kawase/ACES）
│       ├── audio/                  # 零资产 32 声部程序化 Web Audio 合成器
│       └── ui/                     # <=6% 视口 HUD + 共鸣图鉴元数据
├── scripts/
│   ├── check.mjs                   # quick / full / release 共享门禁脚本
│   ├── build-wasm.sh               # Rust -> WASM 构建与大小报告
│   ├── pack-itch.sh                # itch.io HTML5 ZIP 一键打包
│   └── devin-handoff.sh            # Devin 双分支收发与清理脚本
├── docs/                           # 架构、工作流、ADR、美术简报、任务书、日期化记录
├── build/                          # （已忽略）本地审计报告、Devin 产物、压测 JSON
└── dist/                           # （已忽略）itch.io 发布 ZIP
```

## 跨语言零拷贝 ABI 契约

`crates/sim-core/src/protocol.rs` 与 `web/src/wasmBridge.ts` 保持严格字节对齐（由 `cargo test -p sim-core protocol_abi_sizes` 强制守卫）：

| 结构体 | 精确字节数 | 用途 |
| --- | --- | --- |
| `GpuInstance` | `32 B`（8 × `f32`/`u32`） | 单次 `gl.bufferSubData` 零拷贝上传给 Instanced 2D SDF 着色器 |
| `HudSnapshot` | `104 B`（26 × 4 B） | 每帧 HUD、相机震动、色差、Boss 血/盾、遥测快照 |
| `AudioEvent` | `12 B`（3 × 4 B） | 离散声学事件队列（含 `ChainHop` 五声音阶序号） |
| `UpgradeChoice` | `20 B`（5 × `u32`） | 升级 3 选 1 卡片与内置共鸣图鉴配对提示 |

## 自动化 URL 与调试桥

前端入口 `web/src/main.ts` 内置确定性自动化参数与 `window.__LATTICE_DEBUG__` 接口：
- `?bot=off|casual|balanced|skilled`：切换内置自动试玩 Bot
- `?seed=<u32>`：显式确定性种子
- `?act=1|2|3|4`：直跳目标幕次
- `?prestep=<ticks>`：首帧前静默预步进指定帧数（用于帧精确视觉回归截图）
- `?hud=telemetry|clean` & `?mute=1`：控制遥测药丸与静音
