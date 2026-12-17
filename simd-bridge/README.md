# simd-bridge

`simd-bridge` 是一个面向 Rust 的可移植 SIMD 向量化加速库。

项目目标是提供简洁、统一的 API，让用户能够直接调用常用的向量化函数，并在不同 CPU 架构上获得尽可能好的性能。

## 目标能力

- 支持常用 SIMD 向量运算；
- 兼容 x86、ARM、WebAssembly 等平台；
- 根据目标平台选择合适的 SIMD 后端；
- 提供标量实现作为兼容回退；
- 逐步补充数学、归约、掩码和内存操作。

## 当前状态

项目处于早期开发阶段，API 尚未稳定，不建议在生产环境中使用。

## 开始使用

```toml
[dependencies]
simd-bridge = "0.1"
```

示例代码将在 API 稳定后补充。

## 本地开发

```bash
cargo test
cargo fmt --check
cargo clippy --all-targets --all-features
```

## 许可证

本项目采用 MIT 或 Apache-2.0 双许可证。
