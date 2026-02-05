use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

/**
 * Blueshift Anchor 保险库程序
 * 
 * 这是一个简单的去中心化保险库实现，允许用户：
 * 1. 将 lamports 存入保险库（每个用户只能存款一次）
 * 2. 从保险库中提取所有存款（只有原始存款人可以提取）
 * 
 * 核心特性：
 * - 使用 PDA（程序派生地址）确保安全性
 * - 防止重复存款
 * - 确保最低存款金额
 * - 只有存款人可以取款
 * - 使用 CPI（跨程序调用）进行安全的资金转移
 */

declare_id!("22222222222222222222222222222222222222222222");

#[program]
pub mod blueshift_anchor_vault {
    use super::*;

    /**
     * 存款功能
     * 允许用户将 lamports 存入保险库
     * 
     * @param ctx - 包含所有账户的上下文
     * @param amount - 要存入的 lamports 数量
     * @return Result<()> - 成功返回 Ok，失败返回错误
     * 
     * 安全检查：
     * - 验证保险库为空（防止重复存款）
     * - 确保存款金额超过免租金最低限额
     * - 使用 CPI 确保安全的资金转移
     */
    pub fn deposit(ctx: Context<VaultAction>, amount: u64) -> Result<()> {
        // 一次性获取所有需要的数据，减少重复查询
        let vault_lamports = ctx.accounts.vault.lamports();
        let rent_minimum = Rent::get()?.minimum_balance(0);
        
        // 检查保险库是否为空（防止重复存款）
        require_eq!(vault_lamports, 0, VaultError::VaultAlreadyExists);
        
        // 确保存款金额超过系统账户的免租金最低限额
        require_gt!(amount, rent_minimum, VaultError::InvalidAmount);

        // 使用跨程序调用（CPI）将 lamports 从签名者转移到保险库
        let cpi_context = CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            Transfer {
                from: ctx.accounts.signer.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
            },
        );

        // 执行转账操作
        transfer(cpi_context, amount)?;

        Ok(())
    }

    /**
     * 取款功能
     * 允许用户从保险库中提取所有存款
     * 只有原始存款人才能提取资金
     * 
     * @param ctx - 包含所有账户的上下文
     * @return Result<()> - 成功返回 Ok，失败返回错误
     * 
     * 安全检查：
     * - 验证保险库中有资金可以提取
     * - 使用 PDA 签名确保只有存款人可以取款
     * - 转移保险库中的全部余额
     */
    pub fn withdraw(ctx: Context<VaultAction>) -> Result<()> {
        // 一次性获取保险库余额，避免重复查询
        let vault_balance = ctx.accounts.vault.lamports();
        
        // 检查保险库中是否有 lamports 可以提取
        require_neq!(vault_balance, 0, VaultError::InvalidAmount);

        // 获取签名者公钥并创建 PDA 签名者种子
        let signer_key = ctx.accounts.signer.key();
        let signer_seeds: &[&[&[u8]]] = &[&[b"vault", signer_key.as_ref(), &[ctx.bumps.vault]]];

        // 使用跨程序调用（CPI）将保险库中的所有 lamports 转回给签名者
        let cpi_context = CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault.to_account_info(),
                to: ctx.accounts.signer.to_account_info(),
            },
            signer_seeds,
        );

        // 执行转账
        transfer(cpi_context, vault_balance)?;

        Ok(())
    }
}

/**
 * 保险库操作的账户结构
 * 定义了存款和取款操作所需的账户
 * 两个指令共享相同的账户结构，提高代码复用性
 * 
 * 账户安全性：
 * - 每个用户有独立的保险库（通过 PDA 派生）
 * - 保险库只能由对应的签名者访问
 * - 所有账户修改都通过 Anchor 的账户约束进行验证
 */
#[derive(Accounts)]
pub struct VaultAction<'info> {
    /**
     * 签名者账户
     * 这是保险库的所有者，也是唯一可以提取 lamports 的人
     * 需要 mut 属性，因为在转账过程中会修改其余额
     */
    #[account(mut)]
    pub signer: Signer<'info>,

    /**
     * 保险库账户（PDA）
     * 用于存储签名者的 lamports
     * 由种子 [b"vault", signer.key().as_ref()] 派生
     * 
     * mut - 因为转账过程中会修改其余额
     * seeds - 定义如何从种子派生 PDA
     * bump - 存储用于创建有效 PDA 的 bump 值
     * 
     * PDA 安全性：
     * - 只有对应的签名者可以访问其保险库
     * - PDA 无法被外部直接控制
     * - bump 确保 PDA 的有效性
     */
    #[account(
        mut,
        seeds = [b"vault", signer.key().as_ref()],  // PDA 种子：vault 前缀 + 签名者公钥
        bump,  // bump 值，用于确保有效的 PDA
    )]
    pub vault: SystemAccount<'info>,

    /**
     * 系统程序账户
     * 需要包含它，因为我们将使用系统程序的转账指令进行 CPI
     * 检查账户是否可执行且地址是否为系统程序地址
     */
    pub system_program: Program<'info, System>,
}

/**
 * 自定义错误类型
 * 定义了保险库程序可能遇到的各种错误情况
 * 
 * 错误处理原则：
 * - 提供清晰的错误信息
 * - 在适当的时机进行检查
 * - 使用 require 宏进行条件验证
 */
#[error_code]
pub enum VaultError {
    /**
     * 保险库已存在错误
     * 当用户尝试重复存款时触发（保险库中已有资金）
     * 防止用户创建多个保险库
     */
    #[msg("Vault already exists")]
    VaultAlreadyExists,

    /**
     * 无效金额错误
     * 当存款金额过低（低于免租金最低限额）或取款时保险库为空时触发
     * 确保有足够的资金支付账户租金
     */
    #[msg("Invalid amount")]
    InvalidAmount,
}