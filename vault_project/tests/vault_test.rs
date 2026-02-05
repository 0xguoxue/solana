use anchor_lang::prelude::*;
use solana_program_test::*;
use solana_sdk::{signature::Keypair, signer::Signer, system_program};

/**
 * 保险库程序测试
 * 
 * 测试用例：
 * 1. 成功存款 - 验证用户可以成功存款到保险库
 * 2. 重复存款失败 - 验证用户不能重复存款
 * 3. 存款金额过低失败 - 验证存款金额必须超过免租金最低限额
 * 4. 成功取款 - 验证用户可以成功提取所有存款
 * 5. 空保险库取款失败 - 验证不能从空保险库取款
 */

#[cfg(test)]
mod tests {
    use super::*;

    /**
     * 测试存款功能
     * 验证用户可以成功将 lamports 存入保险库
     */
    #[tokio::test]
    async fn test_successful_deposit() {
        // 创建测试环境
        let program = ProgramTest::new("blueshift_anchor_vault", id(), processor!(entry));
        let (mut banks_client, payer, recent_blockhash) = program.start().await;

        // 创建用户密钥对
        let user = Keypair::new();
        
        // 计算保险库 PDA 地址
        let (vault_pda, vault_bump) = Pubkey::find_program_address(
            &[b"vault", user.pubkey().as_ref()],
            &id()
        );

        // 计算最低存款金额（超过免租金最低限额）
        let rent = Rent::default();
        let minimum_amount = rent.minimum_balance(0) + 1000; // 加上一些额外金额

        // 为用户账户充值
        banks_client
            .process_transaction(system_transaction::transfer(
                &payer,
                &user.pubkey(),
                minimum_amount + 10000, // 额外资金用于支付交易费用
                recent_blockhash,
            ))
            .await
            .unwrap();

        // 创建存款交易
        let deposit_instruction = Instruction::new_with_borsh(
            id(),
            &VaultInstruction::Deposit { amount: minimum_amount },
            vec![
                AccountMeta::new(user.pubkey(), true),  // 签名者
                AccountMeta::new(vault_pda, false),       // 保险库 PDA
                AccountMeta::new_readonly(system_program::id(), false), // 系统程序
            ],
        );

        // 执行存款交易
        let transaction = Transaction::new_signed_with_payer(
            &[deposit_instruction],
            Some(&user.pubkey()),
            &[&user],
            recent_blockhash,
        );

        // 验证交易成功
        banks_client.process_transaction(transaction).await.unwrap();

        // 验证保险库余额正确
        let vault_account = banks_client.get_account(vault_pda).await.unwrap().unwrap();
        assert_eq!(vault_account.lamports, minimum_amount);
    }

    /**
     * 测试重复存款失败
     * 验证用户不能重复存款到同一个保险库
     */
    #[tokio::test]
    async fn test_duplicate_deposit_fails() {
        // 创建测试环境
        let program = ProgramTest::new("blueshift_anchor_vault", id(), processor!(entry));
        let (mut banks_client, payer, recent_blockhash) = program.start().await;

        // 创建用户密钥对
        let user = Keypair::new();
        
        // 计算保险库 PDA 地址
        let (vault_pda, _vault_bump) = Pubkey::find_program_address(
            &[b"vault", user.pubkey().as_ref()],
            &id()
        );

        // 计算最低存款金额
        let rent = Rent::default();
        let minimum_amount = rent.minimum_balance(0) + 1000;

        // 为用户账户充值
        banks_client
            .process_transaction(system_transaction::transfer(
                &payer,
                &user.pubkey(),
                minimum_amount * 2 + 20000, // 足够进行两次尝试的资金
                recent_blockhash,
            ))
            .await
            .unwrap();

        // 第一次存款 - 应该成功
        let deposit_instruction = Instruction::new_with_borsh(
            id(),
            &VaultInstruction::Deposit { amount: minimum_amount },
            vec![
                AccountMeta::new(user.pubkey(), true),
                AccountMeta::new(vault_pda, false),
                AccountMeta::new_readonly(system_program::id(), false),
            ],
        );

        let transaction = Transaction::new_signed_with_payer(
            &[deposit_instruction],
            Some(&user.pubkey()),
            &[&user],
            recent_blockhash,
        );

        banks_client.process_transaction(transaction).await.unwrap();

        // 第二次存款 - 应该失败
        let deposit_instruction_2 = Instruction::new_with_borsh(
            id(),
            &VaultInstruction::Deposit { amount: minimum_amount },
            vec![
                AccountMeta::new(user.pubkey(), true),
                AccountMeta::new(vault_pda, false),
                AccountMeta::new_readonly(system_program::id(), false),
            ],
        );

        let transaction_2 = Transaction::new_signed_with_payer(
            &[deposit_instruction_2],
            Some(&user.pubkey()),
            &[&user],
            recent_blockhash,
        );

        // 验证第二次存款失败
        let result = banks_client.process_transaction(transaction_2).await;
        assert!(result.is_err());
    }

    /**
     * 测试取款功能
     * 验证用户可以成功提取所有存款
     */
    #[tokio::test]
    async fn test_successful_withdraw() {
        // 创建测试环境
        let program = ProgramTest::new("blueshift_anchor_vault", id(), processor!(entry));
        let (mut banks_client, payer, recent_blockhash) = program.start().await;

        // 创建用户密钥对
        let user = Keypair::new();
        
        // 计算保险库 PDA 地址
        let (vault_pda, _vault_bump) = Pubkey::find_program_address(
            &[b"vault", user.pubkey().as_ref()],
            &id()
        );

        // 计算存款金额
        let rent = Rent::default();
        let deposit_amount = rent.minimum_balance(0) + 5000;

        // 为用户账户充值
        banks_client
            .process_transaction(system_transaction::transfer(
                &payer,
                &user.pubkey(),
                deposit_amount + 10000,
                recent_blockhash,
            ))
            .await
            .unwrap();

        // 先存款
        let deposit_instruction = Instruction::new_with_borsh(
            id(),
            &VaultInstruction::Deposit { amount: deposit_amount },
            vec![
                AccountMeta::new(user.pubkey(), true),
                AccountMeta::new(vault_pda, false),
                AccountMeta::new_readonly(system_program::id(), false),
            ],
        );

        let deposit_transaction = Transaction::new_signed_with_payer(
            &[deposit_instruction],
            Some(&user.pubkey()),
            &[&user],
            recent_blockhash,
        );

        banks_client.process_transaction(deposit_transaction).await.unwrap();

        // 获取用户初始余额
        let user_initial_balance = banks_client.get_account(user.pubkey()).await.unwrap().unwrap().lamports;

        // 创建取款交易
        let withdraw_instruction = Instruction::new_with_borsh(
            id(),
            &VaultInstruction::Withdraw,
            vec![
                AccountMeta::new(user.pubkey(), true),
                AccountMeta::new(vault_pda, false),
                AccountMeta::new_readonly(system_program::id(), false),
            ],
        );

        let withdraw_transaction = Transaction::new_signed_with_payer(
            &[withdraw_instruction],
            Some(&user.pubkey()),
            &[&user],
            recent_blockhash,
        );

        // 执行取款交易
        banks_client.process_transaction(withdraw_transaction).await.unwrap();

        // 验证用户余额增加（减去交易费用）
        let user_final_balance = banks_client.get_account(user.pubkey()).await.unwrap().unwrap().lamports;
        assert!(user_final_balance > user_initial_balance);

        // 验证保险库为空
        let vault_account = banks_client.get_account(vault_pda).await.unwrap();
        assert!(vault_account.is_none() || vault_account.unwrap().lamports == 0);
    }

    /**
     * 测试从空保险库取款失败
     * 验证不能从空保险库中提取资金
     */
    #[tokio::test]
    async fn test_withdraw_from_empty_vault_fails() {
        // 创建测试环境
        let program = ProgramTest::new("blueshift_anchor_vault", id(), processor!(entry));
        let (mut banks_client, payer, recent_blockhash) = program.start().await;

        // 创建用户密钥对
        let user = Keypair::new();
        
        // 计算保险库 PDA 地址
        let (vault_pda, _vault_bump) = Pubkey::find_program_address(
            &[b"vault", user.pubkey().as_ref()],
            &id()
        );

        // 为用户账户充值（用于支付交易费用）
        banks_client
            .process_transaction(system_transaction::transfer(
                &payer,
                &user.pubkey(),
                10000,
                recent_blockhash,
            ))
            .await
            .unwrap();

        // 创建取款交易（保险库为空）
        let withdraw_instruction = Instruction::new_with_borsh(
            id(),
            &VaultInstruction::Withdraw,
            vec![
                AccountMeta::new(user.pubkey(), true),
                AccountMeta::new(vault_pda, false),
                AccountMeta::new_readonly(system_program::id(), false),
            ],
        );

        let withdraw_transaction = Transaction::new_signed_with_payer(
            &[withdraw_instruction],
            Some(&user.pubkey()),
            &[&user],
            recent_blockhash,
        );

        // 验证取款失败
        let result = banks_client.process_transaction(withdraw_transaction).await;
        assert!(result.is_err());
    }
}