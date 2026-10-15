use super::{
    AuthError, AuthMutation, DisplayName, MutationProof, Password, PasswordHash, Passwords,
    Principal, SessionToken, Username,
    sessions::{Record, Session, State},
    store::{NewAccount, Rotation},
    tokens::{self, TokenHash},
};
use crate::engine::ids::{PlayerId, UserId};
use sha2::{Digest, Sha256};

/// Auth mutation intent; identity fields cannot be supplied by the client.
#[derive(Debug)]
pub enum Mutation {
    /// Create a registered account and rotate the authenticated bootstrap/guest session.
    Register {
        /// Normalized unique account lookup key.
        username: Username,
        /// Validated display text.
        display_name: DisplayName,
        /// Validated secret.
        password: Password,
    },
    /// Authenticate an existing account, without username-enumerating failures.
    Login {
        /// Normalized lookup key.
        username: Username,
        /// Validated secret.
        password: Password,
    },
    /// Generate an ephemeral identity and server-chosen name.
    Guest,
    /// Revoke the current session and return a fresh pre-auth session.
    Logout,
}

impl State {
    pub async fn mutate(&mut self, request: AuthMutation) -> Result<Session, AuthError> {
        let AuthMutation {
            proof,
            mutation,
            address,
        } = request;
        let now = self.clock.now()?.0;
        self.limits.address(address, now)?;
        let key = proof.token.hash();
        self.limits.failure_budget(key, now)?;
        let account_key = match &mutation {
            Mutation::Login { username, .. } | Mutation::Register { username, .. } => {
                Some(TokenHash(Sha256::digest(username.0.as_bytes()).into()))
            }
            Mutation::Guest | Mutation::Logout => None,
        };
        if let Some(key) = account_key {
            self.limits.failure_budget(key, now)?;
        }
        let result = self.change(proof, mutation).await;
        if result.is_err() {
            self.limits.failed(key);
            if let Some(key) = account_key {
                self.limits.failed(key);
            }
        }
        result
    }

    async fn change(
        &mut self,
        proof: MutationProof,
        mutation: Mutation,
    ) -> Result<Session, AuthError> {
        self.policy.check(&proof)?;
        let old_principal = self.resolve(&proof.token).await?;
        self.seated(old_principal.as_ref())?;
        let (principal, account) = match mutation {
            Mutation::Guest => {
                let player_id = PlayerId::from_uuid(tokens::uuid()?);
                (
                    Some(Principal::Guest {
                        player_id,
                        display_name: format!("Guest-{:016x}", player_id.as_uuid().as_u64_pair().1),
                    }),
                    None,
                )
            }
            Mutation::Logout => (None, None),
            Mutation::Register {
                username,
                display_name,
                password,
            } => {
                let phc = Passwords::hash(password).await?;
                let user_id = UserId::from_uuid(tokens::uuid()?);
                let player_id = PlayerId::from_uuid(tokens::uuid()?);
                let principal = Principal::Registered {
                    user_id,
                    player_id,
                    display_name: display_name.0.clone(),
                };
                let account = NewAccount {
                    user_id,
                    player_id,
                    username: username.0,
                    display_name: display_name.0,
                    phc: phc.expose().to_owned(),
                };
                (Some(principal), Some(account))
            }
            Mutation::Login { username, password } => {
                let stored = super::store::account(&self.pool, &username.0).await?;
                let phc = stored
                    .as_ref()
                    .map_or(self.dummy.as_str(), |row| row.password_phc.as_str());
                Passwords::verify(password, PasswordHash::parse(phc)?).await?;
                let stored = stored.ok_or(AuthError::Credentials)?;
                let principal = Principal::Registered {
                    user_id: stored.user_id.parse().map_err(|_| AuthError::Unavailable)?,
                    player_id: stored
                        .player_id
                        .parse()
                        .map_err(|_| AuthError::Unavailable)?,
                    display_name: stored.display_name,
                };
                self.seated(Some(&principal))?;
                (Some(principal), None)
            }
        };
        self.sweep()?;
        self.resolve(&proof.token).await?;
        if !matches!(principal, Some(Principal::Registered { .. })) {
            let ephemeral = self
                .records
                .values()
                .filter(|record| !matches!(record.principal, Some(Principal::Registered { .. })))
                .count();
            let replacing = !matches!(old_principal, Some(Principal::Registered { .. }));
            if ephemeral >= 4096 && !replacing {
                return Err(AuthError::Limited);
            }
        }
        let token = SessionToken::generate()?;
        let now = self.clock.now()?.0;
        let change = Rotation {
            old: proof.token.hash(),
            candidate: token.hash(),
            principal: principal.clone(),
            account,
        };
        super::store::rotate(&self.pool, &change, now).await?;
        #[cfg(test)]
        if let Some(barrier) = self.after_commit.take() {
            barrier
                .reached
                .send(())
                .map_err(|()| AuthError::Unavailable)?;
            barrier.release.await.map_err(|_| AuthError::Unavailable)?;
        }
        self.records.remove(&change.old);
        let lifetime = match principal {
            Some(Principal::Registered { .. }) => 43_200,
            Some(Principal::Guest { .. }) => 86_400,
            None => 600,
        };
        self.insert(
            change.candidate,
            Record::new(principal.clone(), now + lifetime),
        )?;
        Ok(Session { token, principal })
    }
}
