pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::src::interfaces::ilotterystorage::*;
use crate::*;
sol_struct ! (Ticket { "id" : id => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "purchaseTime" : purchase_time => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "expirationTime" : expiration_time => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "redeemed" : redeemed => Value :: Bool (false) => sol_sym_engine :: abi :: AbiType :: Bool ; "userRandom" : user_random => Value :: String (String :: new ()) => sol_sym_engine :: abi :: AbiType :: String ; "commitment" : commitment => Value :: fixed_bytes (32u8 , & []) => sol_sym_engine :: abi :: AbiType :: FixedBytes (32u8) ; "revealed" : revealed => Value :: Bool (false) => sol_sym_engine :: abi :: AbiType :: Bool ; "randomComponent" : random_component => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) ; "revealDeadline" : reveal_deadline => Value :: uint (256u16 , U256 :: ZERO) => sol_sym_engine :: abi :: AbiType :: Uint (256u16) });
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct LotteryStorage {
    pub usdc: Value,
    pub ticket_price: Value,
    pub tickets: Value,
    pub next_ticket_id: Value,
    pub commitments: Value,
    pub next_commit_index: Value,
    pub liquidity: Value,
    pub pending_withdrawal_amount: Value,
    pub withdrawal_request_time: Value,
    pub withdrawal_requested: Value,
    pub solved_challenges: Value,
}
impl LotteryStorage {
    pub fn new() -> Self {
        Self {
            usdc: Value::Default,
            ticket_price: Value::uint(256u16, U256::ZERO),
            tickets: mapping::value_mapping_default(),
            next_ticket_id: Value::uint(256u16, U256::ZERO),
            commitments: Value::Array(Vec::new()),
            next_commit_index: Value::uint(256u16, U256::ZERO),
            liquidity: Value::uint(256u16, U256::ZERO),
            pending_withdrawal_amount: Value::uint(256u16, U256::ZERO),
            withdrawal_request_time: Value::uint(256u16, U256::ZERO),
            withdrawal_requested: Value::Bool(false),
            solved_challenges: mapping::value_mapping_default(),
        }
    }
    pub fn MAX_RANDOM() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(
                256u16,
                I256::from_raw(
                    (Value::parse_int(256u16, "250000")).to_u256().wrapping_mul(
                        (Value::int(
                            256u16,
                            I256::from_raw(
                                (Value::parse_int(256u16, "10"))
                                    .to_u256()
                                    .wrapping_pow((Value::parse_int(256u16, "6")).to_u256()),
                            ),
                        ))
                        .to_u256(),
                    ),
                ),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn MAX_SKILL() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::int(
                256u16,
                I256::from_raw(
                    (Value::parse_int(256u16, "100000")).to_u256().wrapping_mul(
                        (Value::int(
                            256u16,
                            I256::from_raw(
                                (Value::parse_int(256u16, "10"))
                                    .to_u256()
                                    .wrapping_pow((Value::parse_int(256u16, "6")).to_u256()),
                            ),
                        ))
                        .to_u256(),
                    ),
                ),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn MAX_WINNING() -> Value {
        (|| -> EngineResult<Value> {
            Ok(Value::uint(
                256u16,
                (Self::MAX_RANDOM())
                    .to_u256()
                    .wrapping_add((Self::MAX_SKILL()).to_u256()),
            ))
        })()
        .expect("constant evaluation failed")
    }
    pub fn REDEEM_DELAY() -> Value {
        (|| -> EngineResult<Value> { Ok(Value::parse_int(256u16, "86400")) })()
            .expect("constant evaluation failed")
    }
    pub fn usdc_65280(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_usdc());
        Ok(Value::Default)
    }
    pub fn ticket_price_65285(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_ticket_price());
        Ok(Value::Default)
    }
    pub fn max_random_65290(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_max_random());
        Ok(Value::Default)
    }
    pub fn max_skill_65295(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_max_skill());
        Ok(Value::Default)
    }
    pub fn max_winning_65300(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_max_winning());
        Ok(Value::Default)
    }
    pub fn redeem_delay_65305(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_redeem_delay());
        Ok(Value::Default)
    }
    pub fn tickets_65328(&mut self, ctx: &mut ExecCtx, mut index: Value) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        let mut id = Value::uint(256u16, U256::ZERO);
        let mut purchaseTime = Value::uint(256u16, U256::ZERO);
        let mut expirationTime = Value::uint(256u16, U256::ZERO);
        let mut redeemed = Value::Bool(false);
        let mut userRandom = Value::String(String::new());
        let mut commitment = Value::fixed_bytes(32u8, &[]);
        let mut revealed = Value::Bool(false);
        let mut randomComponent = Value::uint(256u16, U256::ZERO);
        let mut revealDeadline = Value::uint(256u16, U256::ZERO);
        return Ok(self.__get_tickets(index));
        Ok(Value::Tuple(vec![
            id,
            purchaseTime,
            expirationTime,
            redeemed,
            userRandom,
            commitment,
            revealed,
            randomComponent,
            revealDeadline,
        ]))
    }
    pub fn next_ticket_id_65333(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_next_ticket_id());
        Ok(Value::Default)
    }
    pub fn commitments_65340(
        &mut self,
        ctx: &mut ExecCtx,
        mut index: Value,
    ) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_commitments(index));
        Ok(Value::Default)
    }
    pub fn next_commit_index_65345(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_next_commit_index());
        Ok(Value::Default)
    }
    pub fn liquidity_65350(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_liquidity());
        Ok(Value::Default)
    }
    pub fn pending_withdrawal_amount_65355(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_pending_withdrawal_amount());
        Ok(Value::Default)
    }
    pub fn withdrawal_request_time_65360(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_withdrawal_request_time());
        Ok(Value::Default)
    }
    pub fn withdrawal_requested_65365(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        fn_guard!(ctx, payable, checked);
        return Ok(self.__get_withdrawal_requested());
        Ok(Value::Default)
    }
    pub fn __get_usdc(&self) -> Value {
        self.usdc.clone()
    }
    pub fn __get_ticket_price(&self) -> Value {
        self.ticket_price.clone()
    }
    pub fn __get_max_random(&self) -> Value {
        Self::MAX_RANDOM()
    }
    pub fn __get_max_skill(&self) -> Value {
        Self::MAX_SKILL()
    }
    pub fn __get_max_winning(&self) -> Value {
        Self::MAX_WINNING()
    }
    pub fn __get_redeem_delay(&self) -> Value {
        Self::REDEEM_DELAY()
    }
    pub fn __get_tickets(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.tickets.clone(), &__key0)
    }
    pub fn __get_next_ticket_id(&self) -> Value {
        self.next_ticket_id.clone()
    }
    pub fn __get_commitments(&self, __key0: Value) -> Value {
        array::value_array_get(
            &self.commitments.clone(),
            &__key0,
            &mut sol_sym_engine::memory::Memory::default(),
        )
        .unwrap_or(Value::Default)
    }
    pub fn __get_next_commit_index(&self) -> Value {
        self.next_commit_index.clone()
    }
    pub fn __get_liquidity(&self) -> Value {
        self.liquidity.clone()
    }
    pub fn __get_pending_withdrawal_amount(&self) -> Value {
        self.pending_withdrawal_amount.clone()
    }
    pub fn __get_withdrawal_request_time(&self) -> Value {
        self.withdrawal_request_time.clone()
    }
    pub fn __get_withdrawal_requested(&self) -> Value {
        self.withdrawal_requested.clone()
    }
    pub fn __get_solved_challenges(&self, __key0: Value) -> Value {
        mapping::value_mapping_get(&self.solved_challenges.clone(), &__key0)
    }
}
