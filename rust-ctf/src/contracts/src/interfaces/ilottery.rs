pub use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc20::ierc20::*;
use crate::contracts::lib_::openzeppelin_contracts::contracts::token::erc721::ierc721::*;
use crate::contracts::lib_::openzeppelin_contracts::contracts::utils::introspection::ierc165::*;
pub use crate::contracts::src::interfaces::ilotterycommon::*;
pub use crate::contracts::src::interfaces::ilotteryextension::*;
pub use crate::contracts::src::interfaces::ilotterystorage::*;
use crate::*;
#[derive(Clone, serde :: Serialize, serde :: Deserialize)]
pub struct ILottery {}
impl ILottery {
    pub fn new() -> Self {
        Self {}
    }
    pub fn deposit_liquidity_63217(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "depositLiquidity"
        )));
        Ok(())
    }
    pub fn request_withdrawal_63222(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "requestWithdrawal"
        )));
        Ok(())
    }
    pub fn execute_withdrawal_63225(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "executeWithdrawal"
        )));
        Ok(())
    }
    pub fn add_commitment_63230(
        &mut self,
        ctx: &mut ExecCtx,
        mut commitment: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "addCommitment"
        )));
        Ok(())
    }
    pub fn purchase_ticket_63237(
        &mut self,
        ctx: &mut ExecCtx,
        mut userRandom: Value,
    ) -> EngineResult<Value> {
        let mut ticketId = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "purchaseTicket"
        )));
        Ok(ticketId)
    }
    pub fn reveal_random_63244(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut reveal: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "revealRandom"
        )));
        Ok(())
    }
    pub fn pending_max_winnings_63249(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "pendingMaxWinnings"
        )));
    }
    pub fn get_available_tickets_63254(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getAvailableTickets"
        )));
    }
    pub fn solve_mulmod15053_63261(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod15053"
        )));
        Ok(())
    }
    pub fn solve_mulmod18015_63268(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod18015"
        )));
        Ok(())
    }
    pub fn solve_mulmod19248_63275(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod19248"
        )));
        Ok(())
    }
    pub fn solve_mulmod25536_63282(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod25536"
        )));
        Ok(())
    }
    pub fn solve_mulmod28111_63289(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod28111"
        )));
        Ok(())
    }
    pub fn solve_mulmod30726_63296(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod30726"
        )));
        Ok(())
    }
    pub fn solve_mulmod34651_63303(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod34651"
        )));
        Ok(())
    }
    pub fn solve_mulmod38257_63310(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod38257"
        )));
        Ok(())
    }
    pub fn solve_mulmod44864_63317(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod44864"
        )));
        Ok(())
    }
    pub fn solve_mulmod48351_63324(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod48351"
        )));
        Ok(())
    }
    pub fn solve_mulmod53568_63331(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod53568"
        )));
        Ok(())
    }
    pub fn solve_mulmod53604_63338(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod53604"
        )));
        Ok(())
    }
    pub fn solve_mulmod61073_63345(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod61073"
        )));
        Ok(())
    }
    pub fn solve_mulmod63592_63352(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod63592"
        )));
        Ok(())
    }
    pub fn solve_mulmod68324_63359(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod68324"
        )));
        Ok(())
    }
    pub fn solve_mulmod69175_63366(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod69175"
        )));
        Ok(())
    }
    pub fn solve_mulmod72570_63373(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod72570"
        )));
        Ok(())
    }
    pub fn solve_mulmod74676_63380(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod74676"
        )));
        Ok(())
    }
    pub fn solve_mulmod77566_63387(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod77566"
        )));
        Ok(())
    }
    pub fn solve_mulmod79137_63394(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod79137"
        )));
        Ok(())
    }
    pub fn solve_mulmod79579_63401(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod79579"
        )));
        Ok(())
    }
    pub fn solve_mulmod81474_63408(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod81474"
        )));
        Ok(())
    }
    pub fn solve_mulmod82984_63415(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod82984"
        )));
        Ok(())
    }
    pub fn solve_mulmod85887_63422(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod85887"
        )));
        Ok(())
    }
    pub fn __fallback(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        return Err(Revert::error(format!("not implemented: {}", "")));
        Ok(())
    }
}
