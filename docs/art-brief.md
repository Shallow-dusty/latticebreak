# CPA 美术资产生成简报（Storefront & Title Key Art）

> **边界铁律**：局内战斗全部实体（主角、6 类敌人、双 Boss、晶屑、弹幕、弹性晶格）**100% 保持 WebGL2 2D SDF 程序化渲染**，确保 Retina 锐度、单 Draw Call 10,000 实体 60fps 与 `< 250 KB` WASM 体量。
>
> CPA 生图仅用于**商店门面、标题大气背景、社交卡片与底盘徽章**，存放于 `web/public/art/`（不存在时前端自动优雅降级至纯暗黑棱镜背景）。

---

## 统一品牌色值规范

| 语义 | Hex | 用途 |
| --- | --- | --- |
| Obsidian Void | `#07080F` | 主虚空底色（避免死黑 `#000000`） |
| Lattice Indigo → Ice | `#1D2845` → `#5BA4E6` | 弹性晶格与应变折射光 |
| Bone Ivory | `#F4F2EC` | 主角棱镜主体、冷峻高光 |
| Electric Cyan | `#5EEAD4` | 休眠晶屑与闪现尾流 |
| Molten Champagne Gold | `#F0C674` | 连锁裂变冲击波与碎晶金弧 |
| Laser Crimson | `#FF2E5B` | 威胁光束与 Boss 核芯点缀 |

**美学基调**：*Dark Prism Brutalism（暗黑棱镜极简主义）* —— 建筑感黑曜石玻璃折射、锐利几何刻面、克制负空间。**禁用**：廉价彩虹赛博霓虹、二次元人物、杂乱眩光、画面内嵌文字（文字统一在前端/SVG 叠加）。

---

## 清单与即用 Prompt

### 1. itch.io 封面图（`web/public/art/itch-cover.png` · 源图 `1260×1000`，缩放 `630×500`）
> Minimalist brutalist geometric indie game key art, aspect ratio 63:50, NO TEXT. Deep obsidian midnight void background (#07080F) with a faint dark indigo perspective grid physically warping outward around a violent golden-champagne crystalline shockwave (#F0C674). At center-left, a razor-sharp bone-ivory faceted diamond prism (#F4F2EC) dashes forward leaving an electric cyan light wake (#5EEAD4). Hundreds of tiny glass shards shatter in concentric rings while crisp laser-crimson energy needles (#FF2E5B) converge from the dark upper-right corner. Museum-grade dark glass refraction, high contrast, ultra-clean edges, zero clutter, no watermark, no text.

### 2. 标题界面大气背景（`web/public/art/title-bg.webp` · `1920×1080`，压至 `< 220 KB` WebP）
> Wide 16:9 dark architectural sci-fi title backdrop, NO TEXT. Ultra-dark obsidian void (#07080F) dominating the left 60% for UI negative space. On the right third, a monumental floating geometric obsidian monolith prism fractured by fine champagne-gold (#F0C674) and ice-cyan (#5EEAD4) light fissures, subtle crimson core glow (#FF2E5B) deep inside the cracks, faint warped wire lattice receding into darkness. Restrained, moody, gallery-grade optical minimalism, no text, no characters.

### 3. 商店页横幅 / X & Devin OG 卡片（`web/public/art/social-og.png` · `1200×630`）
> Wide cinematic 1200x630 indie game banner, NO TEXT. A luminous elastic blue-indigo lattice grid (#1D2845 to #5BA4E6) suspended in obsidian space (#07080F), violently rippling from a cascading chain reaction of golden-white glass shards (#F0C674) exploding across the center-right. A sleek ivory diamond prism (#F4F2EC) slices through the blast wake with cyan plasma trails (#5EEAD4), contrasted against sharp crimson laser beams (#FF2E5B) from the edges. Ultra-crisp architectural glass aesthetic, dramatic negative space on left for logo overlay, no text.

### 4. 三款底盘徽章（`web/public/art/chassis-{0,1,2}.png` · `512×512`）
- `chassis-0.png`（**VECTRA-01**）：Symmetrical bone-ivory faceted diamond crest with fine cyan geometric halo rings on `#07080F`, minimalist architectural vector-glass emblem, no text.
- `chassis-1.png`（**AETHER-VORTEX**）：Spiraling obsidian-and-cyan gravity vortex emblem with golden orbiting crystal shards on `#07080F`, brutalist minimal icon, no text.
- `chassis-2.png`（**GLASS-EDGE**）：Razor-thin fractured crimson-edged obsidian crystal spearhead emblem with molten champagne-gold core on `#07080F`, brutalist minimal icon, no text.
