# Sandcastle 同场景视觉对照报告

- 生成时间: 2026-11-24T05:50:26.593Z
- 测试案例数: 1
- Rust WebGPU 渲染成功: 1 / 1
- 已有原版 CesiumJS 基准图: 1
- 原版视觉误差 <= 2%: 0 / 1
- 原版视觉误差 <= 10%: 1 / 1
- 平均像素差异率 (threshold=0.25): 8.69%
- 平均 RMSE: 0.1205

| 案例 ID | 格式 | Rust 状态 | 非空像素 | 原版基准 | 差异像素率 | RMSE | 差异图 |
| --- | --- | --- | ---: | --- | ---: | ---: | --- |
| 3d-tiles-photogrammetry-classification | variants | passed | 514744 | yes | 8.69% | 0.1205 | [diff](../target/e2e-results/sandcastle-diff/3d-tiles-photogrammetry-classification.png) |
