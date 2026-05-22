# smi_helloworld

本目录是一个**独立嵌套 Cargo workspace**（`smi_helloworld/Cargo.toml`），用于演示：

1. 在 Caliptra ROM 映射（`test-harness/scripts/rom.ld`，48 KiB @ `0x0`）上运行的 **`no_std` 固件**；
2. 通过 `caliptra-test-harness` 的 `println!` 在仿真 UART 上输出一行 **`hello_world`**；
3. 主机程序使用 **`caliptra_builder::elf2rom`** 将 ELF 转为 ROM 镜像，再用 **`caliptra_hw_model::DefaultHwModel`** 启动并等待该输出。

**说明：** 未修改仓库根目录 `Cargo.toml` 的 `[workspace].members`。嵌套 workspace 的 `[workspace.dependencies]` 由根清单中的依赖表复制并改写路径（`path = "api"` → `path = "../api"`）；若根工作区依赖大版本升级，这里可能需要同步更新。

## 前置

```bash
rustup target add riscv32imc-unknown-none-elf
```

## 构建与运行

在 **`smi_helloworld` 目录下**执行：

```bash
cd smi_helloworld

# 1) 交叉编译固件（firmware profile，与仓库其它固件一致）
cargo build -p smi-helloworld-fw \
  --target riscv32imc-unknown-none-elf \
  --profile firmware

# 2) 编译并运行主机侧加载器：读 ELF → elf2rom → 仿真运行
cargo run -p smi-helloworld-host
```

若 ELF 不在默认路径（`smi_helloworld/target/riscv32imc-unknown-none-elf/firmware/smi-helloworld-fw`），可显式传入：

```bash
cargo run -p smi-helloworld-host -- /path/to/smi-helloworld-fw
```

成功时终端应出现：`OK: saw hello_world on simulated UART.`

## 目录结构

| 路径 | 作用 |
|------|------|
| `Cargo.toml` | 嵌套 workspace 定义 + 与根清单对齐的 `[workspace.dependencies]` |
| `fw/` | RISC-V 固件 crate（`build.rs` 链接 `../../test-harness/scripts/rom.ld`） |
| `host/` | 主机工具：读 ELF、`elf2rom`、`DefaultHwModel` |
| `Cargo.lock` | 嵌套 workspace 锁文件（首次 `cargo build` 生成） |
