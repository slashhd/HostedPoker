use super::{Action, EngineError, FakeGame, View, backend};
use backend::protocol::adapter::RoomAdapter;

pub struct Adapter;
impl RoomAdapter<FakeGame> for Adapter {
    type ClientAction = Action;
    type ClientView = View;
    fn decode_action(action: Action) -> Result<Action, EngineError> {
        Ok(action)
    }
    fn encode_view(view: View) -> View {
        view
    }
}
