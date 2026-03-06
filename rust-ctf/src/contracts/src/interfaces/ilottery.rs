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
    pub fn deposit_liquidity_64989(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "depositLiquidity"
        )));
        Ok(())
    }
    pub fn request_withdrawal_64994(
        &mut self,
        ctx: &mut ExecCtx,
        mut amount: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "requestWithdrawal"
        )));
        Ok(())
    }
    pub fn execute_withdrawal_64997(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "executeWithdrawal"
        )));
        Ok(())
    }
    pub fn add_commitment_65002(
        &mut self,
        ctx: &mut ExecCtx,
        mut commitment: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "addCommitment"
        )));
        Ok(())
    }
    pub fn purchase_ticket_65009(
        &mut self,
        ctx: &mut ExecCtx,
        mut userRandom: Value,
    ) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        let mut ticketId = Value::uint(256u16, U256::ZERO);
        return Err(Revert::error(format!(
            "not implemented: {}",
            "purchaseTicket"
        )));
        Ok(ticketId)
    }
    pub fn reveal_random_65016(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut reveal: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "revealRandom"
        )));
        Ok(())
    }
    pub fn pending_max_winnings_65021(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "pendingMaxWinnings"
        )));
        Ok(Value::Default)
    }
    pub fn get_available_tickets_65026(&mut self, ctx: &mut ExecCtx) -> EngineResult<Value> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "getAvailableTickets"
        )));
        Ok(Value::Default)
    }
    pub fn solve_mulmod15053_65033(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod15053"
        )));
        Ok(())
    }
    pub fn solve_mulmod18015_65040(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod18015"
        )));
        Ok(())
    }
    pub fn solve_mulmod19248_65047(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod19248"
        )));
        Ok(())
    }
    pub fn solve_mulmod25536_65054(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod25536"
        )));
        Ok(())
    }
    pub fn solve_mulmod28111_65061(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod28111"
        )));
        Ok(())
    }
    pub fn solve_mulmod30726_65068(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod30726"
        )));
        Ok(())
    }
    pub fn solve_mulmod34651_65075(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod34651"
        )));
        Ok(())
    }
    pub fn solve_mulmod38257_65082(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod38257"
        )));
        Ok(())
    }
    pub fn solve_mulmod44864_65089(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod44864"
        )));
        Ok(())
    }
    pub fn solve_mulmod48351_65096(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod48351"
        )));
        Ok(())
    }
    pub fn solve_mulmod53568_65103(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod53568"
        )));
        Ok(())
    }
    pub fn solve_mulmod53604_65110(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod53604"
        )));
        Ok(())
    }
    pub fn solve_mulmod61073_65117(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod61073"
        )));
        Ok(())
    }
    pub fn solve_mulmod63592_65124(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod63592"
        )));
        Ok(())
    }
    pub fn solve_mulmod68324_65131(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod68324"
        )));
        Ok(())
    }
    pub fn solve_mulmod69175_65138(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod69175"
        )));
        Ok(())
    }
    pub fn solve_mulmod72570_65145(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod72570"
        )));
        Ok(())
    }
    pub fn solve_mulmod74676_65152(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod74676"
        )));
        Ok(())
    }
    pub fn solve_mulmod77566_65159(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod77566"
        )));
        Ok(())
    }
    pub fn solve_mulmod79137_65166(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod79137"
        )));
        Ok(())
    }
    pub fn solve_mulmod79579_65173(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod79579"
        )));
        Ok(())
    }
    pub fn solve_mulmod81474_65180(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod81474"
        )));
        Ok(())
    }
    pub fn solve_mulmod82984_65187(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod82984"
        )));
        Ok(())
    }
    pub fn solve_mulmod85887_65194(
        &mut self,
        ctx: &mut ExecCtx,
        mut ticketId: Value,
        mut x: Value,
    ) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!(
            "not implemented: {}",
            "solveMulmod85887"
        )));
        Ok(())
    }
    pub fn __fallback(&mut self, ctx: &mut ExecCtx) -> EngineResult<()> {
        let __fn_arith_guard = unsafe { ArithGuard::enter_checked(&mut ctx.arith_mode) };
        return Err(Revert::error(format!("not implemented: {}", "")));
        Ok(())
    }
}
