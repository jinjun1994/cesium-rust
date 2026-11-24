# Sandcastle 同场景视觉对照报告

- 生成时间: 2026-11-24T04:36:55.303Z
- 测试案例数: 1
- Rust WebGPU 渲染成功: 1 / 1
- 已有原版 CesiumJS 基准图: 1
- 原版视觉误差 <= 2%: 1 / 1
- 原版视觉误差 <= 10%: 1 / 1
- 平均像素差异率 (threshold=0.25): 1.72%
- 平均 RMSE: 0.0691

| 案例 ID | 格式 | Rust 状态 | 非空像素 | 原版基准 | 差异像素率 | RMSE | 差异图 |
| --- | --- | --- | ---: | --- | ---: | ---: | --- |
| web-map-tile-service-picking | variants | passed | 494055 | yes | 1.72% | 0.0691 | [diff](../target/e2e-results/sandcastle-diff/web-map-tile-service-picking.png) |
