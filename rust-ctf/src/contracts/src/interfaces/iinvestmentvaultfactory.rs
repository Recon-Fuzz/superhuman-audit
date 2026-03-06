pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
pub use crate::contracts::src::interfaces::iidlemarket::*;
pub use crate::contracts::src::interfaces::iinvestmentvault::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct IInvestmentVaultFactory {}
impl IInvestmentVaultFactory {
    pub fn new() -> Self {
        Self {}
    }
    pub fn vaults_by_asset_64372(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
        mut index: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "vaultsByAsset"
        )));
        Ok(Value::Default)
    }
    pub fn idle_markets_64381(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "idleMarkets")));
        Ok(Value::Default)
    }
    pub fn protocol_to_asset_64390(
        &mut self,
        ctx: &mut ExecCtx,
        mut vaultAddress: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "protocolToAsset"
        )));
        Ok(Value::Default)
    }
    pub fn get_vaults_by_asset_64400(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getVaultsByAsset"
        )));
        Ok(Value::Default)
    }
    pub fn create_investment_vault_64415(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
        mut name: Value,
        mut symbol: Value,
        mut initialDelay: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut vaultAddress = Value::Default;
        return Err(Revert::error(format!(
            "not implemented: {}",
            "createInvestmentVault"
        )));
        Ok(vaultAddress)
    }
    pub fn emit_investment_vault_created_64423(
        &self,
        ctx: &mut ExecCtx,
        asset: &Value,
        vault: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "InvestmentVaultCreated",
            "",
            &[("asset", asset.clone()), ("vault", vault.clone())],
            &[],
        )
    }
    pub fn emit_idle_market_created_64430(
        &self,
        ctx: &mut ExecCtx,
        asset: &Value,
        idleMarket: &Value,
    ) -> EngineResult<()> {
        events::emit_event(
            ctx,
            "IdleMarketCreated",
            "",
            &[("asset", asset.clone())],
            &[("idleMarket", idleMarket.clone())],
        )
    }
}
