# Blueshift Anchor Vault - 去中心化保险库

这是一个使用 Anchor 框架构建的简单去中心化保险库程序，允许用户在 Solana 区块链上安全地存储和提取 lamports。

## 🎯 项目概述

这个保险库程序展示了以下核心概念：
- **PDA (程序派生地址)** - 为每个用户创建唯一的保险库账户
- **CPI (跨程序调用)** - 安全地进行资金转移
- **账户约束** - 确保操作的安全性和正确性
- **错误处理** - 提供清晰的错误信息

## 🚀 核心功能

### 1. 存款功能 (`deposit`)
- ✅ 允许用户将 lamports 存入个人保险库
- ✅ 每个用户只能存款一次（防止重复存款）
- ✅ 最低存款金额限制（超过免租金最低限额）
- ✅ 使用 CPI 确保安全的资金转移

### 2. 取款功能 (`withdraw`)
- ✅ 允许用户提取保险库中的所有存款
- ✅ 只有原始存款人可以取款
- ✅ 使用 PDA 签名确保安全性
- ✅ 转移保险库中的全部余额

## 🏗️ 程序架构

### 账户结构 (`VaultAction`)
```rust
pub struct VaultAction<'info> {
    pub signer: Signer<'info>,           // 用户签名者
    pub vault: SystemAccount<'info>,     // 保险库 PDA 账户
    pub system_program: Program<'info, System>, // 系统程序
}
```

### PDA 派生
保险库地址通过以下种子派生：
```
seeds = [b"vault", signer.key().as_ref()]
```

### 错误类型 (`VaultError`)
- `VaultAlreadyExists` - 保险库已存在（防止重复存款）
- `InvalidAmount` - 无效金额（存款过低或取款时保险库为空）

## 🔒 安全特性

1. **PDA 安全性**
   - 每个用户有独立的保险库
   - PDA 无法被外部直接控制
   - 只有对应用户才能访问其保险库

2. **操作安全性**
   - 防止重复存款
   - 确保最低存款金额
   - 只有存款人可以取款
   - 使用 CPI 进行安全的资金转移

3. **账户验证**
   - 所有账户修改通过 Anchor 约束验证
   - 使用 `require` 宏进行条件检查
   - 提供清晰的错误信息

## 🧪 测试用例

程序包含完整的测试套件，验证以下场景：

1. **成功存款** - 验证用户可以成功存款
2. **重复存款失败** - 验证不能重复存款
3. **成功取款** - 验证用户可以提取所有存款
4. **空保险库取款失败** - 验证不能从空保险库取款

## 🛠️ 安装和使用

### 前提条件
- Rust 和 Cargo
- Solana CLI
- Anchor CLI

### 构建程序
```bash
anchor build
```

### 运行测试
```bash
anchor test
```

### 部署程序
```bash
anchor deploy
```

## 💡 使用示例

### 存款
```typescript
// 计算保险库 PDA
const [vaultPda] = await PublicKey.findProgramAddress(
  [Buffer.from("vault"), user.publicKey.toBuffer()],
  programId
);

// 调用存款指令
await program.methods
  .deposit(new anchor.BN(1000000)) // 存入 1,000,000 lamports
  .accounts({
    signer: user.publicKey,
    vault: vaultPda,
    systemProgram: SystemProgram.programId,
  })
  .signers([user])
  .rpc();
```

### 取款
```typescript
// 调用取款指令（提取所有存款）
await program.methods
  .withdraw()
  .accounts({
    signer: user.publicKey,
    vault: vaultPda,
    systemProgram: SystemProgram.programId,
  })
  .signers([user])
  .rpc();
```

## 📚 学习要点

### 核心概念
1. **PDA (程序派生地址)**
   - 如何派生和使用 PDA
   - PDA 的安全优势
   - 在 CPI 中使用 PDA 签名

2. **CPI (跨程序调用)**
   - 如何调用其他程序
   - CPI 上下文创建
   - 使用 PDA 进行签名

3. **账户约束**
   - `mut` 约束的使用
   - `seeds` 和 `bump` 的使用
   - 账户验证的重要性

4. **错误处理**
   - 自定义错误类型
   - 使用 `require` 宏
   - 提供清晰的错误信息

### 最佳实践
- 详细的代码注释
- 完整的错误处理
- 全面的测试覆盖
- 清晰的架构设计

## 🔧 技术栈

- **Anchor Framework** - Solana 程序开发框架
- **Rust** - 系统编程语言
- **Solana Program Library** - 系统程序接口

## 📄 许可证

MIT License - 详见 LICENSE 文件

## 🤝 贡献

欢迎提交 Issue 和 Pull Request 来改进这个项目！

---

**注意**：这是一个教学示例程序，用于演示 Anchor 框架的核心概念。在生产环境中使用时，请进行充分的安全审计和测试。