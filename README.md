<<<<<<< HEAD
# Solana Web3 项目集合

本项目包含了多个基于Solana区块链的开发项目，涵盖了Pinocchio框架和Anchor框架的实现。

## 📁 项目结构

### 1. blueshift_vault/ - Pinocchio金库程序
基于Pinocchio框架的去中心化金库实现，特点：
- 零拷贝内存访问
- 结构化指令处理
- 跨程序调用(CPI)
- PDA签名机制
- 支持存款和取款功能

### 2. blueshift_anchor_escrow/ - Anchor托管程序
基于Anchor框架的安全代币交换托管程序，包含：
- 创建托管(Make)
- 接受托管(Take)
- 退款(Refund)
- 完整的测试套件

### 3. vault_project/ - Anchor保险库项目
Anchor框架实现的保险库程序，包含构建问题处理文档。

### 4. SPLToken.rs - SPL代币操作示例
TypeScript实现的SPL代币创建和铸造示例。

## 🛠️ 技术栈

- **Rust** - 主要开发语言
- **Pinocchio** - 零依赖Solana程序框架
- **Anchor** - Solana程序开发框架
- **TypeScript** - 客户端交互和测试
- **Solana CLI** - 区块链交互工具

## 📚 学习要点

### Pinocchio特性
- 零拷贝设计
- 最小化依赖
- 高性能执行
- no_std兼容性

### Solana核心概念
- 程序派生地址(PDA)
- 跨程序调用(CPI)
- 账户模型
- 指令处理
- 关联代币账户(ATA)

## 🔧 构建和部署

每个项目都有独立的构建配置：
- Pinocchio项目: `cargo build-sbf`
- Anchor项目: `anchor build`

详细的构建说明请参考各项目的README文件。

## 📖 文档

- [PinocchioCustody.md](PinocchioCustody.md) - Pinocchio托管程序完整教程
- [blueshift_vault/ARCHITECTURE.md](blueshift_vault/ARCHITECTURE.md) - 技术架构文档
- [vault_project/问题处理文档.md](vault_project/问题处理文档.md) - 构建问题处理经验

## 🎯 项目特色

1. **渐进式学习** - 从简单金库到复杂托管程序
2. **多框架对比** - Pinocchio vs Anchor实现
3. **完整测试** - 包含单元测试和集成测试
4. **中文文档** - 详细的中文注释和说明
5. **实战经验** - 包含实际构建问题的解决方案

## 📄 许可证

MIT License - 详见各项目的LICENSE文件
=======
# solana
>>>>>>> ee443f7392158e22db463f731d0b642817227ded
