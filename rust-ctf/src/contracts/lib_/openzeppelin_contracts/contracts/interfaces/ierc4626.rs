use crate :: * ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: ierc20 :: { IERC20 } ; pub use crate :: contracts :: lib_ :: openzeppelin_contracts :: contracts :: token :: erc20 :: extensions :: ierc20metadata :: { IERC20Metadata } ;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IERC4626 {}
impl IERC4626 {
    pub fn new() -> Self {
        Self {}
    }
    pub fn emit_deposit_40071(
        &self,
        ctx: &mut ExecCtx,
        sender: &Value,
        owner: &Value,
        assets: &Value,
        shares: &Value,
    ) {
        events::emit_event(
            ctx,
            "Deposit",
            "",
            &[("sender", sender.clone()), ("owner", owner.clone())],
            &[("assets", assets.clone()), ("shares", shares.clone())],
        );
    }
    pub fn emit_withdraw_40083(
        &self,
        ctx: &mut ExecCtx,
        sender: &Value,
        receiver: &Value,
        owner: &Value,
        assets: &Value,
        shares: &Value,
    ) {
        events::emit_event(
            ctx,
            "Withdraw",
            "",
            &[
                ("sender", sender.clone()),
                ("receiver", receiver.clone()),
                ("owner", owner.clone()),
            ],
            &[("assets", assets.clone()), ("shares", shares.clone())],
        );
    }
    pub fn asset_40089(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let mut assetTokenAddress = Value::Address(Address::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "asset")));
        Ok(assetTokenAddress)
    }
    pub fn total_assets_40095(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let mut totalManagedAssets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "totalAssets")));
        Ok(totalManagedAssets)
    }
    pub fn convert_to_shares_40103(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "convertToShares"
        )));
        Ok(shares)
    }
    pub fn convert_to_assets_40111(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "convertToAssets"
        )));
        Ok(assets)
    }
    pub fn max_deposit_40119(
        &mut self,
        ctx: &mut ExecCtx,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let mut maxAssets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxDeposit")));
        Ok(maxAssets)
    }
    pub fn preview_deposit_40127(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "previewDeposit"
        )));
        Ok(shares)
    }
    pub fn deposit_40137(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "deposit")));
        Ok(shares)
    }
    pub fn max_mint_40145(
        &mut self,
        ctx: &mut ExecCtx,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let mut maxShares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxMint")));
        Ok(maxShares)
    }
    pub fn preview_mint_40153(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "previewMint")));
        Ok(assets)
    }
    pub fn mint_40163(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
    ) -> EngineResult<Value> {
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "mint")));
        Ok(assets)
    }
    pub fn max_withdraw_40171(
        &mut self,
        ctx: &mut ExecCtx,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let mut maxAssets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxWithdraw")));
        Ok(maxAssets)
    }
    pub fn preview_withdraw_40179(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
    ) -> EngineResult<Value> {
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "previewWithdraw"
        )));
        Ok(shares)
    }
    pub fn withdraw_40191(
        &mut self,
        ctx: &mut ExecCtx,
        mut assets: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let mut shares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "withdraw")));
        Ok(shares)
    }
    pub fn max_redeem_40199(&mut self, ctx: &mut ExecCtx, mut owner: Value) -> EngineResult<Value> {
        let mut maxShares = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "maxRedeem")));
        Ok(maxShares)
    }
    pub fn preview_redeem_40207(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
    ) -> EngineResult<Value> {
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "previewRedeem"
        )));
        Ok(assets)
    }
    pub fn redeem_40219(
        &mut self,
        ctx: &mut ExecCtx,
        mut shares: Value,
        mut receiver: Value,
        mut owner: Value,
    ) -> EngineResult<Value> {
        let mut assets = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!("not implemented: {}", "redeem")));
        Ok(assets)
    }
}
