# Sandcastle 同场景视觉对照报告

- 生成时间: 2026-11-24T06:51:06.325Z
- 测试案例数: 2
- Rust WebGPU 渲染成功: 2 / 2
- 已有原版 CesiumJS 基准图: 2
- 原版视觉误差 <= 2%: 0 / 2
- 原版视觉误差 <= 10%: 1 / 2
- 平均像素差异率 (threshold=0.25): 10.17%
- 平均 RMSE: 0.1263

| 案例 ID | 格式 | Rust 状态 | 非空像素 | 原版基准 | 差异像素率 | RMSE | 差异图 |
| --- | --- | --- | ---: | --- | ---: | ---: | --- |
| bloom | variants | passed | 518117 | yes | 17.62% | 0.1750 | [diff](../target/e2e-results/sandcastle-diff/bloom.png) |
| web-map-tile-service-picking | variants | passed | 493718 | yes | 2.71% | 0.0776 | [diff](../target/e2e-results/sandcastle-diff/web-map-tile-service-picking.png) |
