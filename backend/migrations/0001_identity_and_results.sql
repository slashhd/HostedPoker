CREATE TABLE users (
    user_id TEXT PRIMARY KEY NOT NULL CHECK (length(user_id) = 36),
    player_id TEXT NOT NULL UNIQUE CHECK (length(player_id) = 36),
    username TEXT NOT NULL UNIQUE CHECK (
        length(username) BETWEEN 3 AND 24 AND
        username NOT GLOB '*[^a-z0-9_]*' AND instr(username, char(0)) = 0
    ),
    password_phc TEXT NOT NULL CHECK (
        password_phc GLOB '$argon2id$v=19$m=*,t=*,p=*$*$*' AND
        instr(password_phc, char(0)) = 0
    ),
    display_name TEXT NOT NULL CHECK (
        length(display_name) BETWEEN 1 AND 32 AND instr(display_name, char(0)) = 0
    )
) STRICT;

CREATE TABLE user_stats (
    user_id TEXT PRIMARY KEY NOT NULL REFERENCES users(user_id),
    hands_played INTEGER NOT NULL DEFAULT 0 CHECK (hands_played >= 0),
    hands_won INTEGER NOT NULL DEFAULT 0 CHECK (hands_won BETWEEN 0 AND hands_played),
    showdowns_played INTEGER NOT NULL DEFAULT 0 CHECK (showdowns_played BETWEEN 0 AND hands_played),
    showdowns_won INTEGER NOT NULL DEFAULT 0 CHECK (
        showdowns_won BETWEEN 0 AND showdowns_played AND showdowns_won <= hands_won
    ),
    chips_won INTEGER NOT NULL DEFAULT 0 CHECK (chips_won >= 0),
    chips_lost INTEGER NOT NULL DEFAULT 0 CHECK (chips_lost >= 0)
) STRICT;

CREATE TABLE sessions (
    token_hash BLOB PRIMARY KEY NOT NULL CHECK (length(token_hash) = 32),
    user_id TEXT NOT NULL REFERENCES users(user_id),
    created_at INTEGER NOT NULL CHECK (created_at BETWEEN 0 AND 9223372036854171007),
    last_seen_at INTEGER NOT NULL CHECK (last_seen_at >= created_at AND last_seen_at <= absolute_expires_at),
    idle_expires_at INTEGER NOT NULL CHECK (
        idle_expires_at > last_seen_at AND idle_expires_at <= last_seen_at + 43200 AND
        idle_expires_at <= absolute_expires_at
    ),
    absolute_expires_at INTEGER NOT NULL CHECK (
        absolute_expires_at > created_at AND absolute_expires_at <= created_at + 604800
    )
) STRICT;

CREATE INDEX sessions_user_id ON sessions(user_id);

CREATE TABLE completed_hands (
    hand_id TEXT PRIMARY KEY NOT NULL CHECK (length(hand_id) = 36),
    room_id TEXT NOT NULL CHECK (length(room_id) = 36),
    incarnation_id TEXT NOT NULL CHECK (length(incarnation_id) = 36),
    completed_at INTEGER NOT NULL CHECK (completed_at >= 0),
    payload_hash BLOB NOT NULL CHECK (length(payload_hash) = 32)
) STRICT;

CREATE TABLE hand_results (
    hand_id TEXT NOT NULL REFERENCES completed_hands(hand_id),
    user_id TEXT NOT NULL REFERENCES users(user_id),
    start_stack INTEGER NOT NULL CHECK (start_stack >= 0),
    end_stack INTEGER NOT NULL CHECK (end_stack >= 0),
    net_delta INTEGER NOT NULL CHECK (net_delta = end_stack - start_stack),
    unmatched_refund INTEGER NOT NULL CHECK (unmatched_refund BETWEEN 0 AND end_stack),
    awards INTEGER NOT NULL CHECK (awards BETWEEN 0 AND end_stack - unmatched_refund),
    won INTEGER NOT NULL CHECK (won IN (0, 1) AND won = (awards > 0)),
    showdown_played INTEGER NOT NULL CHECK (showdown_played IN (0, 1)),
    showdown_won INTEGER NOT NULL CHECK (showdown_won = (showdown_played AND won)),
    PRIMARY KEY (hand_id, user_id)
) STRICT;
