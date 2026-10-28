#[path = "room_fixture.rs"]
mod fixture;
pub use fixture::*;

use openholdem_backend::auth::{
    AuthError, AuthMutation, DisplayName, Mutation, MutationProof, Password, SessionToken, Username,
};

impl Fixture {
    pub async fn register(
        &mut self,
        name: &str,
    ) -> Result<SessionToken, Box<dyn std::error::Error>> {
        self.identity(Mutation::Register {
            username: Username::parse(name)?,
            display_name: DisplayName::parse(name)?,
            password: Password::account("account password")?,
        })
        .await
    }
}

pub fn logout(token: &SessionToken) -> Result<AuthMutation, AuthError> {
    Ok(AuthMutation {
        proof: MutationProof::new(
            token.clone(),
            [
                "https://poker.example",
                "application/json",
                token.csrf().expose(),
            ],
        )?,
        mutation: Mutation::Logout,
        address: address(0),
    })
}
