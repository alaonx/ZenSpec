<p align="center">
  <img src="assets/app_icon_512.png" alt="ZenSpec Logo" width="72" height="72" />
</p>

<h1 align="center">ZenSpec</h1>

<p align="center">
  <strong>机械工程师的 Spotlight 级极速离线速查面板</strong>
</p>

<p align="center">
  完全本地离线 · 零后台联网 · 纯 Rust 原生构建 · 单文件 7.54 MB · 零 VC++ 依赖
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-v0.1.1-2563eb?style=flat-square" alt="Version" height="20" />&nbsp;
  <img src="https://img.shields.io/badge/license-Apache--2.0-10b981?style=flat-square" alt="License" height="20" />&nbsp;
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS-475569?style=flat-square" alt="Platform" height="20" />&nbsp;
  <img src="https://img.shields.io/badge/Windows%20x64-7.54%20MB-0f172a?style=flat-square" alt="Binary Size" height="20" />
</p>

## 界面预览

### 深色主题 · 极限与配合速查 + 矢量公差带示意图
![ZenSpec 深色公差配合视图](assets/screenshots/preview_dark.png)

### 浅色主题 · 公制螺纹 / 攻丝底孔 / 三针测量
![ZenSpec 浅色公制螺纹视图](assets/screenshots/preview_light.png)

---

## 核心功能与参考标准

| 模块 | 查询示例与核心能力 | 参考标准 |
|---|---|---|
| **极限与配合** | `40H7/g6`、`40H7`、`Φ25 g6`、`50H7/s6` — 完整 `0 < D <= 3150 mm` 精确标准表值、矢量公差带图示、间隙/过盈性质判定与多格式 CAD 标注一键复制 | GB/T 1800.1 / 1800.2-2020<br>ISO 286-1 / 286-2:2010 |
| **未注公差** | `未注 80`、`iso2768 120` — 线性尺寸、倒圆倒角与角度 f / m / c / v 四级未注公差 | GB/T 1804-2000<br>ISO 2768-1:1989 |
| **公制螺纹与三针** | `M8`、`M10x1.25`、`M16x1.5` — 大/中/小径、切削与挤压攻丝底孔、光孔过孔、内六角沉头孔、三针最佳针径与 M 值 | GB/T 196 / ISO 68-1<br>GB/T 5277 / GB/T 152.2 |
| **常用标准件** | `6205`、`键 40`、`挡圈 25` — 深沟球轴承（6000/6200/6300 系列）、普通平键与键槽、孔/轴用弹性挡圈 | GB/T 276 / GB/T 1096<br>GB/T 893 / GB/T 894 |
| **材料与型材算重** | `304 120*50*3`、`45 圆棒 30*200`、`304 管 50*3*1000`、`Q235 方管 40*40*2*6000` — 18+ 常用材料单件重、单米重与表面积 | 常用机械工程材料手册 |
| **切削参数与换算** | `切削 d10 vc120 fz0.05 z4`、`Ra 1.6`、`12.5mm to in`、`250Nm to kgfm`、`sin(30)*50` — 转速/进给/MRR、粗糙度对照、工程单位换算与算式求值 | GB/T 1031 / ISO 4287 |

---

## 极速上手

1. 启动 `zenspec.exe`，支持全局快捷键一键唤起（Windows 自动绑定 `Alt+Q`，冲突时回退 `Alt+Space` / `Ctrl+Alt+S`）。
2. 输入任意工程表达式，毫秒级呈现结构化参数与矢量公差带图。
3. 按 `Enter` 立即复制主 CAD 标注（如 `%%c40H7/g6`、`%%c40H7(+0.025/0)`），按 `Esc` 清空输入。
4. 支持切换顶部五大分类进行鼠标点选联动，并支持迷你模式、置顶模式与深/浅双主题。

---

## 从源码构建

```bash
cargo test --workspace
cargo build --release -p spec-app
```

## 隐私与开源协议

- **完全离线**：日常查询与计算 100% 本地完成，零后台联网；仅在「关于」窗口支持用户手动检查 GitHub Releases 新版本。
- **开源协议**：[Apache License 2.0](LICENSE)
