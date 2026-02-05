use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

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
     */
    pub fn deposit(ctx: Context<VaultAction>, amount: u64) -> Result<()> {
        // 检查保险库是否为空（防止重复存款）
        // 如果保险库中已经存在 lamports，说明用户已经存款，不允许再次存款
        require_eq!(
            ctx.accounts.vault.lamports(), 
            0, 
            VaultError::VaultAlreadyExists
        );

        // 确保存款金额超过系统账户的免租金最低限额
        // 这是为了确保账户有足够的资金支付租金
        require_gt!(
            amount, 
            Rent::get()?.minimum_balance(0), 
            VaultError::InvalidAmount
        );

        // 使用跨程序调用（CPI）将 lamports 从签名者转移到保险库
        // 创建 CPI 上下文，指定系统程序为调用目标
        let cpi_context = CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            Transfer {
                from: ctx.accounts.signer.to_account_info(),    // 资金来源账户（签名者）
                to: ctx.accounts.vault.to_account_info(),      // 资金目标账户（保险库）
            },
        );

        // 执行转账操作
        transfer(cpi_context, amount)?;

        // 记录存款成功的日志
        msg!("存款成功: 用户 {} 存入了 {} lamports", ctx.accounts.signer.key(), amount);

        Ok(())
    }

    /**
     * 取款功能
     * 允许用户从保险库中提取所有存款
     * 只有原始存款人才能提取资金
     * 
     * @param ctx - 包含所有账户的上下文
     * @return Result<()> - 成功返回 Ok，失败返回错误
     */
    pub fn withdraw(ctx: Context<VaultAction>) -> Result<()> {
        // 检查保险库中是否有 lamports 可以提取
        // 如果保险库为空，则不能执行取款操作
        require_neq!(
            ctx.accounts.vault.lamports(), 
            0, 
            VaultError::InvalidAmount
        );

        // 获取保险库中的总余额（即将提取的全部金额）
        let vault_balance = ctx.accounts.vault.lamports();

        // 创建 PDA 签名者种子
        // PDA（程序派生地址）允许程序代表其进行签名
        // 种子包含：vault 前缀 + 签名者公钥 + bump（用于确保有效的 PDA）
        let signer_key = ctx.accounts.signer.key();
        let signer_seeds: &[&[&[u8]]] = &[&[b"vault", signer_key.as_ref(), &[ctx.bumps.vault]]];

        // 使用跨程序调用（CPI）将保险库中的所有 lamports 转回给签名者
        // 使用 new_with_signer 因为我们需要使用 PDA 进行签名
        let cpi_context = CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault.to_account_info(),    // 资金来源账户（保险库）
                to: ctx.accounts.signer.to_account_info(),   // 资金目标账户（签名者）
            },
            signer_seeds,  // PDA 签名种子
        );

        // 执行转账，转移保险库中的所有 lamports
        transfer(cpi_context, vault_balance)?;

        // 记录取款成功的日志
        msg!("取款成功: 用户 {} 提取了 {} lamports", ctx.accounts.signer.key(), vault_balance);

        Ok(())
    }
}

/**
 * 保险库操作的账户结构
 * 定义了存款和取款操作所需的账户
 * 两个指令共享相同的账户结构，提高代码复用性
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
 */
#[error_code]
pub enum VaultError {
    /**
     * 保险库已存在错误
     * 当用户尝试重复存款时触发（保险库中已有资金）
     */
    #[msg("Vault already exists")]
    VaultAlreadyExists,

    /**
     * 无效金额错误
     * 当存款金额过低（低于免租金最低限额）或取款时保险库为空时触发
     */
    #[msg("Invalid amount")]
    InvalidAmount,
}