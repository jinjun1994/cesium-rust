# Sandcastle 同场景视觉对照报告

- 生成时间: 2026-11-13T08:45:48.241Z
- 测试案例数: 16
- Rust WebGPU 渲染成功: 16 / 16
- 已有原版 CesiumJS 基准图: 16
- 原版视觉误差 <= 2%: 0 / 16
- 原版视觉误差 <= 10%: 4 / 16
- 平均像素差异率 (threshold=0.25): 22.19%
- 平均 RMSE: 0.1715

| 案例 ID | 格式 | Rust 状态 | 非空像素 | 原版基准 | 差异像素率 | RMSE | 差异图 |
| --- | --- | --- | ---: | --- | ---: | ---: | --- |
| box | entities | passed | 397351 | yes | 12.34% | 0.1336 | [diff](../target/e2e-results/sandcastle-diff/box.png) |
| cylinders-and-cones | entities | passed | 491516 | yes | 14.11% | 0.1574 | [diff](../target/e2e-results/sandcastle-diff/cylinders-and-cones.png) |
| plane | entities | passed | 427268 | yes | 70.92% | 0.3248 | [diff](../target/e2e-results/sandcastle-diff/plane.png) |
| spheres-and-ellipsoids | entities | passed | 415660 | yes | 18.22% | 0.1703 | [diff](../target/e2e-results/sandcastle-diff/spheres-and-ellipsoids.png) |
| czml-spheres-and-ellipsoids | czml | passed | 416248 | yes | 12.12% | 0.1490 | [diff](../target/e2e-results/sandcastle-diff/czml-spheres-and-ellipsoids.png) |
| czml-cones-and-cylinders | czml | passed | 491516 | yes | 11.61% | 0.1487 | [diff](../target/e2e-results/sandcastle-diff/czml-cones-and-cylinders.png) |
| czml-box | czml | passed | 395311 | yes | 12.94% | 0.1370 | [diff](../target/e2e-results/sandcastle-diff/czml-box.png) |
| wall | entities | passed | 414033 | yes | 28.01% | 0.1989 | [diff](../target/e2e-results/sandcastle-diff/wall.png) |
| czml-wall | czml | passed | 306829 | yes | 43.52% | 0.2609 | [diff](../target/e2e-results/sandcastle-diff/czml-wall.png) |
| circles-and-ellipses | entities | passed | 416875 | yes | 14.39% | 0.1494 | [diff](../target/e2e-results/sandcastle-diff/circles-and-ellipses.png) |
| czml-circles-and-ellipses | czml | passed | 417165 | yes | 67.88% | 0.3076 | [diff](../target/e2e-results/sandcastle-diff/czml-circles-and-ellipses.png) |
| czml-point | czml | passed | 518400 | yes | 23.70% | 0.1928 | [diff](../target/e2e-results/sandcastle-diff/czml-point.png) |
| box-outline-dev | primitives | passed | 76860 | yes | 6.33% | 0.1031 | [diff](../target/e2e-results/sandcastle-diff/box-outline-dev.png) |
| cylinder-outline-dev | primitives | passed | 76860 | yes | 6.33% | 0.1030 | [diff](../target/e2e-results/sandcastle-diff/cylinder-outline-dev.png) |
| sphere-outline-dev | primitives | passed | 76860 | yes | 6.33% | 0.1047 | [diff](../target/e2e-results/sandcastle-diff/sphere-outline-dev.png) |
| ellipsoid-outline-dev | primitives | passed | 76860 | yes | 6.29% | 0.1022 | [diff](../target/e2e-results/sandcastle-diff/ellipsoid-outline-dev.png) |
