# Sandcastle 同场景视觉对照报告

- 生成时间: 2026-11-24T06:09:26.107Z
- 测试案例数: 1
- Rust WebGPU 渲染成功: 1 / 1
- 已有原版 CesiumJS 基准图: 1
- 原版视觉误差 <= 2%: 0 / 1
- 原版视觉误差 <= 10%: 0 / 1
- 平均像素差异率 (threshold=0.25): 14.69%
- 平均 RMSE: 0.1673

| 案例 ID | 格式 | Rust 状态 | 非空像素 | 原版基准 | 差异像素率 | RMSE | 差异图 |
| --- | --- | --- | ---: | --- | ---: | ---: | --- |
| terrain-exaggeration | variants | passed | 516315 | yes | 14.69% | 0.1673 | [diff](../target/e2e-results/sandcastle-diff/terrain-exaggeration.png) |
