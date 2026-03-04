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
    pub fn vaults_by_asset_62600(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
        mut index: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "vaultsByAsset"
        )));
    }
    pub fn idle_markets_62609(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!("not implemented: {}", "idleMarkets")));
    }
    pub fn protocol_to_asset_62618(
        &mut self,
        ctx: &mut ExecCtx,
        mut vaultAddress: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "protocolToAsset"
        )));
    }
    pub fn get_vaults_by_asset_62628(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
    ) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getVaultsByAsset"
        )));
    }
    pub fn create_investment_vault_62643(
        &mut self,
        ctx: &mut ExecCtx,
        mut asset: Value,
        mut name: Value,
        mut symbol: Value,
        mut initialDelay: Value,
    ) -> EngineResult<Value> {
        let mut vaultAddress = Value::Default;
        return Err(Revert::error(format!(
            "not implemented: {}",
            "createInvestmentVault"
        )));
        Ok(vaultAddress)
    }
    pub fn emit_investment_vault_created_62651(
        &self,
        ctx: &mut ExecCtx,
        asset: &Value,
        vault: &Value,
    ) {
        events::emit_event(
            ctx,
            "InvestmentVaultCreated",
            "",
            &[("asset", asset.clone()), ("vault", vault.clone())],
            &[],
        );
    }
    pub fn emit_idle_market_created_62658(
        &self,
        ctx: &mut ExecCtx,
        asset: &Value,
        idleMarket: &Value,
    ) {
        events::emit_event(
            ctx,
            "IdleMarketCreated",
            "",
            &[("asset", asset.clone())],
            &[("idleMarket", idleMarket.clone())],
        );
    }
}
