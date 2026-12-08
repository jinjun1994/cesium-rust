# Sandcastle 同场景视觉对照报告

- 生成时间: 2026-12-08T06:43:22.691Z
- 测试案例数: 1
- Rust WebGPU 渲染成功: 1 / 1
- 已有原版 CesiumJS 基准图: 1
- 原版视觉误差 <= 2%: 0 / 1
- 原版视觉误差 <= 10%: 0 / 1
- 平均像素差异率 (threshold=0.25): 97.27%
- 平均 RMSE: 0.5121

| 案例 ID | 格式 | Rust 状态 | 非空像素 | 原版基准 | 差异像素率 | RMSE | 差异图 |
| --- | --- | --- | ---: | --- | ---: | ---: | --- |
| panorama | variants | passed | 518400 | yes | 97.27% | 0.5121 | [diff](../target/e2e-results/sandcastle-diff/panorama.png) |
