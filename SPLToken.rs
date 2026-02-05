/** 挑战：铸造 SPL 代币
 *
 * 在这个挑战中，你将创建一个 SPL 代币！
 *
 * 目标：
 *   使用 Web3.js 和 SPL 代币库在单个交易中铸造 SPL 代币。
 *
 * 任务：
 *   1. 创建一个 SPL 铸币账户。
 *   2. 初始化铸币，设置 6 位小数，并将你的公钥（feePayer）作为铸币和冻结权限。
 *   3. 为你的公钥（feePayer）创建一个关联代币账户来持有铸造的代币。
 *   4. 向你的关联代币账户铸造 21,000,000 个代币。
 *   5. 签名并发送交易。
 */

import {
  Keypair,
  Connection,
  sendAndConfirmTransaction,
  SystemProgram,
  Transaction,
} from "@solana/web3.js";

import {
  createAssociatedTokenAccountInstruction,
  createInitializeMint2Instruction,
  createMintToInstruction,
  createMintToCheckedInstruction,
  MINT_SIZE,
  getMinimumBalanceForRentExemptMint,
  TOKEN_PROGRAM_ID,
  getAssociatedTokenAddressSync,

  ASSOCIATED_TOKEN_PROGRAM_ID
} from "@solana/spl-token";

import bs58 from "bs58";

// 从钱包文件导入我们的密钥对
const feePayer = Keypair.fromSecretKey(
  // ⚠️ 不安全的密钥。不要在此挑战之外使用
  bs58.decode(process.env.SECRET)
);

// 创建到 RPC 端点的连接
const connection = new Connection(
  process.env.RPC_ENDPOINT,
  "confirmed"
);

// TypeScript 代码的入口点（我们将调用这个）
async function main() {
  try {

    // 为铸币账户生成新的密钥对
    const mint = Keypair.generate();

    const mintRent = await getMinimumBalanceForRentExemptMint(connection);

    // 从这里开始

    // 创建铸币账户指令
    // 使用 SystemProgram.createAccount 创建一个新的账户来存储铸币信息
    // 需要支付租金免除的最低余额，并分配足够的空间来存储铸币数据
    const createAccountIx = SystemProgram.createAccount({
      fromPubkey: feePayer.publicKey,  // 支付账户创建费用的账户
      newAccountPubkey: mint.publicKey,  // 新铸币账户的公钥
      lamports: mintRent,  // 租金免除所需的最低 lamports 数量
      space: MINT_SIZE,  // 铸币账户所需的空间大小（由 SPL 代币程序定义）
      programId: TOKEN_PROGRAM_ID,  // 拥有这个账户的程序（SPL 代币程序）
    });

    // 初始化铸币账户指令
    // 设置小数位数为 6，并将铸币和冻结权限设置为费用支付者（你）
    const initializeMintIx = createInitializeMint2Instruction(
      mint.publicKey,  // 要初始化的铸币账户地址
      6,  // 小数位数（6 位小数，意味着 1 个代币 = 1,000,000 个最小单位）
      feePayer.publicKey,  // 铸币权限（可以铸造新代币的账户）
      feePayer.publicKey,  // 冻结权限（可以冻结代币转账的账户）
      TOKEN_PROGRAM_ID  // SPL 代币程序 ID
    );

    // 计算关联代币账户的地址
    // 关联代币账户是系统自动为每个用户和每种代币生成的账户
    const associatedTokenAccount = getAssociatedTokenAddressSync(
      mint.publicKey,  // 代币铸币地址
      feePayer.publicKey,  // 代币所有者的地址
      false,  // 是否使用所有者作为账户的权威（通常为 false）
      TOKEN_PROGRAM_ID,  // SPL 代币程序 ID
      ASSOCIATED_TOKEN_PROGRAM_ID  // 关联代币程序 ID
    );

    // 创建关联代币账户指令
    // 如果关联代币账户不存在，则需要创建它
    const createAssociatedTokenAccountIx = createAssociatedTokenAccountInstruction(
      feePayer.publicKey,  // 支付创建费用的账户
      associatedTokenAccount,  // 要创建的关联代币账户地址
      feePayer.publicKey,  // 代币账户的所有者
      mint.publicKey,  // 代币铸币地址
      TOKEN_PROGRAM_ID,  // SPL 代币程序 ID
      ASSOCIATED_TOKEN_PROGRAM_ID  // 关联代币程序 ID
    );

    // 设置要铸造的代币数量
    // 由于小数位数是 6，所以 21,000,000 个代币 = 21,000,000 * 10^6 个最小单位
    const mintAmount = 21_000_000 * Math.pow(10, 6);  // 21,000,000 个代币，考虑 6 位小数

    // 创建铸造代币指令（带检查版本）
    // 这个指令将代币从铸币账户铸造到指定的代币账户
    const mintToCheckedIx = createMintToCheckedInstruction(
      mint.publicKey,  // 铸币账户地址（代币的来源）
      associatedTokenAccount,  // 接收代币的账户地址
      feePayer.publicKey,  // 铸币权限（必须有权铸造代币）
      mintAmount,  // 要铸造的代币数量（以最小单位计算）
      6,  // 小数位数（用于检查）
      TOKEN_PROGRAM_ID  // SPL 代币程序 ID
    );


    const recentBlockhash = await connection.getLatestBlockhash();

    const transaction = new Transaction({
      feePayer: feePayer.publicKey,
      blockhash: recentBlockhash.blockhash,
      lastValidBlockHeight: recentBlockhash.lastValidBlockHeight
    }).add(
        createAccountIx,
        initializeMintIx,
        createAssociatedTokenAccountIx,
        mintToCheckedIx
    );

    const transactionSignature = await sendAndConfirmTransaction(
      connection,
      transaction,
      [feePayer, mint]  // 签名者列表：feePayer 支付交易费用，mint 是新建的铸币账户
    );

    console.log("铸币地址:", mint.publicKey.toBase58());
    console.log("交易签名:", transactionSignature);
    console.log("关联代币账户地址:", associatedTokenAccount.toBase58());
    console.log("铸造代币数量:", (mintAmount / Math.pow(10, 6)).toLocaleString(), "个代币");
  } catch (error) {
    console.error(`哎呀，出了点问题: ${error}`);
  }
}

// 调用 main 函数来执行代币铸造
main().then(() => {
  console.log("代币铸造完成！");
}).catch((error) => {
  console.error("程序执行失败:", error);
});