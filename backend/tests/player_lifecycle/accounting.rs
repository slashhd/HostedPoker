use super::fixture::{Fixture, Result};
use openholdem_backend::engine::{
    ids::PlayerId,
    money::ChipAmount,
    nlhe::{
        betting::Action,
        evaluator::evaluate_seven,
        view::{PlayerView, SeatStatus, ViewPhase},
    },
    outcome::PendingOutcome,
};
use serde_json::json;

pub struct AllInProof {
    player: PlayerId,
    start: PlayerView,
}

impl AllInProof {
    pub async fn arrange(f: &mut Fixture) -> Result<Self> {
        let table = f.table.as_ref().ok_or("table")?;
        let player = table.player(1)?;
        let start = table
            .handle
            .snapshot::<openholdem_backend::ws::nlhe::NlheAdapter>(table.member(1)?)
            .await?;
        assert_eq!(start.turn.ok_or("original all-in turn")?.player, player);
        assert_eq!(start.view.recipient, player);
        f.act(Action::AllIn).await?;
        let before = f.native().await?;
        let seat = before
            .view
            .seats
            .iter()
            .find(|seat| seat.player_id == player)
            .ok_or("original all-in seat")?;
        assert_eq!(seat.status, SeatStatus::AllIn);
        assert_eq!(seat.stack, ChipAmount::ZERO);
        f.command(1, json!({"type":"set_sit_out","sitOut":true}))
            .await?;
        assert_eq!(f.native().await?.view, before.view);
        f.act(Action::Call).await?;
        f.act(Action::Call).await?;
        Ok(Self {
            player,
            start: start.view,
        })
    }

    pub fn check(&self, frozen: &PendingOutcome, pending: &PlayerView) -> Result {
        assert_eq!(Some(frozen.start().hand_id()), self.start.hand_id);
        assert_eq!(pending.hand_id, self.start.hand_id);
        assert_eq!(pending.phase, ViewPhase::Settling);
        assert!(pending.last_result.is_none());
        let starting_stack = self.check_original_participant(frozen, pending)?;
        assert_eq!(pending.pots.len(), 1);
        let pot = pending.pots.first().ok_or("contested pot")?;
        assert!(pot.eligible().contains(&self.player));
        assert_eq!(pot.eligible().len(), 3);
        assert_eq!(frozen.results().len(), 3);
        let [flop_first, flop_second, flop_third, turn, river] = pending.board.as_slice() else {
            return Err("complete showdown board".into());
        };
        let ranks = pending
            .showdown_reveals
            .iter()
            .map(|reveal| {
                evaluate_seven(&[
                    reveal.cards[0],
                    reveal.cards[1],
                    *flop_first,
                    *flop_second,
                    *flop_third,
                    *turn,
                    *river,
                ])
                .map(|rank| (reveal.player_id, rank))
            })
            .collect::<std::result::Result<Vec<_>, _>>()?;
        assert_eq!(ranks.len(), 3);
        let best = ranks
            .iter()
            .map(|(_, rank)| *rank)
            .max()
            .ok_or("showdown ranks")?;
        let winners = u64::try_from(ranks.iter().filter(|(_, rank)| *rank == best).count())?;
        let share = ChipAmount::new(pot.amount().value() / winners)?;
        assert_eq!(pot.amount().value() % winners, 0);
        let mut starting_total = ChipAmount::ZERO;
        let mut ending_total = ChipAmount::ZERO;
        let mut awards = ChipAmount::ZERO;
        for seat in &self.start.seats {
            let starting = seat.stack.checked_add(seat.hand_commitment)?;
            assert_eq!(starting, starting_stack);
            assert_eq!(
                frozen.start().participant(seat.player_id)?.starting_stack(),
                starting
            );
            let held = pending
                .seats
                .iter()
                .find(|held| held.player_id == seat.player_id)
                .ok_or("pending participant")?;
            assert_eq!(held.status, SeatStatus::AllIn);
            assert_eq!(held.stack, ChipAmount::ZERO);
            assert_eq!(held.hand_commitment, starting);
            assert!(pot.eligible().contains(&seat.player_id));
            let settlement = frozen
                .results()
                .iter()
                .find(|result| result.player_id() == seat.player_id)
                .ok_or("frozen participant result")?;
            assert!(settlement.showdown_played());
            let (_, rank) = ranks
                .iter()
                .find(|(player, _)| *player == seat.player_id)
                .ok_or("participant showdown rank")?;
            assert_eq!(
                settlement.award(),
                if *rank == best {
                    share
                } else {
                    ChipAmount::ZERO
                }
            );
            assert_eq!(settlement.refund(), ChipAmount::ZERO);
            assert_eq!(
                settlement.end_stack(),
                held.stack
                    .checked_add(settlement.award())?
                    .checked_add(settlement.refund())?
            );
            starting_total = starting_total.checked_add(starting)?;
            ending_total = ending_total.checked_add(settlement.end_stack())?;
            awards = awards.checked_add(settlement.award())?;
        }
        assert_eq!(starting_total, ending_total);
        assert_eq!(awards, starting_total);
        assert_eq!(pot.amount(), starting_total);
        assert!(awards > ChipAmount::ZERO);
        Ok(())
    }

    fn check_original_participant(
        &self,
        frozen: &PendingOutcome,
        pending: &PlayerView,
    ) -> Result<ChipAmount> {
        let original = self
            .start
            .seats
            .iter()
            .find(|seat| seat.player_id == self.player)
            .ok_or("original participant")?;
        let starting_stack = original.stack.checked_add(original.hand_commitment)?;
        let participant = frozen.start().participant(self.player)?;
        assert_eq!(participant.starting_stack(), starting_stack);
        assert_eq!(participant.user_id(), None);
        let result = frozen
            .results()
            .iter()
            .find(|result| result.player_id() == self.player)
            .ok_or("original all-in result")?;
        assert!(result.showdown_played());
        assert_eq!(
            result.end_stack(),
            result.award().checked_add(result.refund())?
        );
        assert_eq!(result.won(), result.award() > ChipAmount::ZERO);
        assert_eq!(result.showdown_won(), result.won());
        let reveal = pending
            .showdown_reveals
            .iter()
            .find(|reveal| reveal.player_id == self.player)
            .ok_or("original all-in showdown")?;
        assert_eq!(reveal.cards.as_slice(), self.start.own_cards);
        Ok(starting_stack)
    }
}
