type DeepReadonly<T> = T extends string | number | boolean | null ? T : { readonly [Key in keyof T]: DeepReadonly<T[Key]> };
export type BlindSeats = DeepReadonly<{
/**
 *Wire field `small`.
 */
small: SeatIndex,
/**
 *Wire field `big`.
 */
big: SeatIndex, }>;
export type ChangeKind = DeepReadonly<"state_changed" | "hand_completed" | "hand_started">;
export type ChipAmount = DeepReadonly<string & { readonly __brand: 'ChipAmount' }>;
export type ChipCount = DeepReadonly<number & { readonly __brand: 'ChipCount' }>;
export type ChipMode = DeepReadonly<{ "type": "numeric", } | { "type": "automatic", } | { "type": "custom",
/**
 *Wire field `starting_inventory`.
 */
startingInventory: Array<ChipSelection>, }>;
export type ChipMovement = DeepReadonly<{ "type": "contribution",
/**
 *Wire field `movement_id`.
 */
movementId: MovementId,
/**
 *Wire field `player_id`.
 */
playerId: PlayerId,
/**
 *Wire field `amount`.
 */
amount: ChipAmount, } | { "type": "award",
/**
 *Wire field `movement_id`.
 */
movementId: MovementId,
/**
 *Wire field `player_id`.
 */
playerId: PlayerId,
/**
 *Wire field `amount`.
 */
amount: ChipAmount, } | { "type": "refund",
/**
 *Wire field `movement_id`.
 */
movementId: MovementId,
/**
 *Wire field `player_id`.
 */
playerId: PlayerId,
/**
 *Wire field `amount`.
 */
amount: ChipAmount, }>;
export type ChipSelection = DeepReadonly<{
/**
 *Wire field `denomination`.
 */
denomination: ChipAmount,
/**
 *Wire field `count`.
 */
count: ChipCount, }>;
export type ClientMessage = DeepReadonly<{ "type": "hello",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId,
/**
 *Wire field `csrf_token`.
 */
csrfToken: string, } | { "type": "subscribe_lobby",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId, } | { "type": "subscribe_room",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId,
/**
 *Wire field `room_id`.
 */
roomId: RoomId,
/**
 *Wire field `incarnation_id`.
 */
incarnationId: IncarnationId, } | { "type": "request_snapshot",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId,
/**
 *Wire field `room_id`.
 */
roomId: RoomId,
/**
 *Wire field `incarnation_id`.
 */
incarnationId: IncarnationId, } | { "type": "player_action",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId,
/**
 *Wire field `room_id`.
 */
roomId: RoomId,
/**
 *Wire field `incarnation_id`.
 */
incarnationId: IncarnationId,
/**
 *Wire field `revision`.
 */
revision: Revision,
/**
 *Wire field `hand_id`.
 */
handId: HandId,
/**
 *Wire field `turn_id`.
 */
turnId: TurnId,
/**
 *Wire field `action`.
 */
action: PlayerAction, } | { "type": "set_sit_out",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId,
/**
 *Wire field `room_id`.
 */
roomId: RoomId,
/**
 *Wire field `incarnation_id`.
 */
incarnationId: IncarnationId,
/**
 *Wire field `sit_out`.
 */
sitOut: boolean, } | { "type": "leave_room",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId,
/**
 *Wire field `room_id`.
 */
roomId: RoomId,
/**
 *Wire field `incarnation_id`.
 */
incarnationId: IncarnationId, } | { "type": "rebuy",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId,
/**
 *Wire field `room_id`.
 */
roomId: RoomId,
/**
 *Wire field `incarnation_id`.
 */
incarnationId: IncarnationId,
/**
 *Wire field `amount`.
 */
amount: ChipAmount, } | { "type": "start",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId,
/**
 *Wire field `room_id`.
 */
roomId: RoomId,
/**
 *Wire field `incarnation_id`.
 */
incarnationId: IncarnationId, } | { "type": "skip_result",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId,
/**
 *Wire field `room_id`.
 */
roomId: RoomId,
/**
 *Wire field `incarnation_id`.
 */
incarnationId: IncarnationId,
/**
 *Wire field `hand_id`.
 */
handId: HandId, } | { "type": "pause",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId,
/**
 *Wire field `room_id`.
 */
roomId: RoomId,
/**
 *Wire field `incarnation_id`.
 */
incarnationId: IncarnationId, } | { "type": "resume",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId,
/**
 *Wire field `room_id`.
 */
roomId: RoomId,
/**
 *Wire field `incarnation_id`.
 */
incarnationId: IncarnationId, } | { "type": "close",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId,
/**
 *Wire field `room_id`.
 */
roomId: RoomId,
/**
 *Wire field `incarnation_id`.
 */
incarnationId: IncarnationId, } | { "type": "update_settings",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId,
/**
 *Wire field `room_id`.
 */
roomId: RoomId,
/**
 *Wire field `incarnation_id`.
 */
incarnationId: IncarnationId,
/**
 *Wire field `settings`.
 */
settings: RoomSettings,
/**
 *Wire field `access`.
 */
access?: RoomAccessUpdate, }>;
export type CommandId = DeepReadonly<string & { readonly __brand: 'CommandId' }>;
export type CommandStatus = DeepReadonly<{ "type": "accepted", } | { "type": "rejected",
/**
 *Wire field `error`.
 */
error: ProtocolError, }>;
export type CommittedResult = DeepReadonly<{
/**
 *Wire field `hand_id`.
 */
handId: HandId,
/**
 *Wire field `players`.
 */
players: Array<PlayerResult>, }>;
export type Counter = DeepReadonly<string & { readonly __brand: 'Counter' }>;
export type Fixtures = DeepReadonly<{
/**
 *Wire field `client`.
 */
client: Array<ClientMessage>,
/**
 *Wire field `server`.
 */
server: Array<ServerMessage>,
/**
 *Wire field `rest_request`.
 */
restRequest: Array<RestRequest>,
/**
 *Wire field `rest_response`.
 */
restResponse: Array<RestResponse>, }>;
export type HandCategory = DeepReadonly<{ "type": "high_card", } | { "type": "pair", } | { "type": "two_pair", } | { "type": "three_of_a_kind", } | { "type": "straight", } | { "type": "flush", } | { "type": "full_house", } | { "type": "four_of_a_kind", } | { "type": "straight_flush", }>;
export type HandId = DeepReadonly<string & { readonly __brand: 'HandId' }>;
export type IncarnationId = DeepReadonly<string & { readonly __brand: 'IncarnationId' }>;
export type LegalAction = DeepReadonly<{ "type": "fold", } | { "type": "check", } | { "type": "call",
/**
 *Wire field `debit`.
 */
debit: ChipAmount, } | { "type": "bet",
/**
 *Wire field `minimum_to_amount`.
 */
minimumToAmount: ChipAmount,
/**
 *Wire field `maximum_to_amount`.
 */
maximumToAmount: ChipAmount, } | { "type": "raise",
/**
 *Wire field `minimum_to_amount`.
 */
minimumToAmount: ChipAmount,
/**
 *Wire field `maximum_to_amount`.
 */
maximumToAmount: ChipAmount, } | { "type": "all_in",
/**
 *Wire field `to_amount`.
 */
toAmount: ChipAmount, }>;
export type LifetimeStats = DeepReadonly<{
/**
 *Wire field `hands_played`.
 */
handsPlayed: Counter,
/**
 *Wire field `hands_won`.
 */
handsWon: Counter,
/**
 *Wire field `showdowns_played`.
 */
showdownsPlayed: Counter,
/**
 *Wire field `showdowns_won`.
 */
showdownsWon: Counter,
/**
 *Wire field `chips_won`.
 */
chipsWon: Counter,
/**
 *Wire field `chips_lost`.
 */
chipsLost: Counter,
/**
 *Wire field `biggest_win`.
 */
biggestWin: Counter,
/**
 *Wire field `biggest_loss`.
 */
biggestLoss: Counter, }>;
export type LobbyPart = DeepReadonly<{
/**
 * Revision shared by every part in this set.
 */
revision: Revision,
/**
 * Zero-based position in the set.
 */
partIndex: LobbyPartIndex,
/**
 * Number of parts, including one part for an empty lobby.
 */
partCount: LobbyPartCount,
/**
 * Number of rooms across the complete set.
 */
totalRooms: LobbyRoomCount,
/**
 * Ordered public summaries in this fragment.
 */
rooms: Array<RoomSummary>, }>;
export type LobbyPartCount = DeepReadonly<number & { readonly __brand: 'LobbyPartCount' }>;
export type LobbyPartIndex = DeepReadonly<number & { readonly __brand: 'LobbyPartIndex' }>;
export type LobbyRoomCount = DeepReadonly<number & { readonly __brand: 'LobbyRoomCount' }>;
export type LobbySnapshot = DeepReadonly<{
/**
 *Wire field `revision`.
 */
revision: Revision,
/**
 *Wire field `rooms`.
 */
rooms: Array<RoomSummary>, }>;
export type MovementId = DeepReadonly<string & { readonly __brand: 'MovementId' }>;
export type NetDelta = DeepReadonly<string & { readonly __brand: 'NetDelta' }>;
export type OccupiedSeats = DeepReadonly<number & { readonly __brand: 'OccupiedSeats' }>;
export type PasswordUpdate = DeepReadonly<{ "type": "keep", } | { "type": "remove", } | { "type": "set",
/**
 * Input only; never included in a room projection.
 */
value: string, }>;
export type Phase = DeepReadonly<{ "type": "waiting", } | { "type": "preflop", } | { "type": "flop", } | { "type": "turn", } | { "type": "river", } | { "type": "settling", } | { "type": "result_display", } | { "type": "paused", } | { "type": "persistence_failed", } | { "type": "closed", }>;
export type PlayerAction = DeepReadonly<{ "type": "fold", } | { "type": "check", } | { "type": "call",
/**
 *Wire field `payment_selection`.
 */
paymentSelection: Array<ChipSelection> | null, } | { "type": "bet",
/**
 *Wire field `to_amount`.
 */
toAmount: ChipAmount,
/**
 *Wire field `payment_selection`.
 */
paymentSelection: Array<ChipSelection> | null, } | { "type": "raise",
/**
 *Wire field `to_amount`.
 */
toAmount: ChipAmount,
/**
 *Wire field `payment_selection`.
 */
paymentSelection: Array<ChipSelection> | null, } | { "type": "all_in",
/**
 *Wire field `payment_selection`.
 */
paymentSelection: Array<ChipSelection> | null, }>;
export type PlayerId = DeepReadonly<string & { readonly __brand: 'PlayerId' }>;
export type PlayerResult = DeepReadonly<{
/**
 *Wire field `player_id`.
 */
playerId: PlayerId,
/**
 *Wire field `end_stack`.
 */
endStack: ChipAmount,
/**
 *Wire field `net`.
 */
net: NetDelta,
/**
 *Wire field `award`.
 */
award: ChipAmount,
/**
 *Wire field `unmatched_refund`.
 */
unmatchedRefund: ChipAmount, }>;
export type PotView = DeepReadonly<{
/**
 *Wire field `amount`.
 */
amount: ChipAmount,
/**
 *Wire field `eligible_player_ids`.
 */
eligiblePlayerIds: Array<PlayerId>, }>;
export type ProtocolError = DeepReadonly<{ "type": "PROTOCOL_MISMATCH",
/**
 *Wire field `supported_version`.
 */
supportedVersion: number, } | { "type": "INVALID_MESSAGE", } | { "type": "UNAUTHORIZED", } | { "type": "FORBIDDEN", } | { "type": "CSRF_REJECTED", } | { "type": "GUEST_STATS_UNAVAILABLE", } | { "type": "ROOM_UNAVAILABLE", } | { "type": "ROOM_FULL", } | { "type": "INVALID_SETTINGS", } | { "type": "INVALID_PASSWORD", } | { "type": "COMMAND_ID_REUSED", } | { "type": "STALE_INCARNATION", } | { "type": "STALE_HAND", } | { "type": "STALE_TURN", } | { "type": "STALE_REVISION", } | { "type": "ILLEGAL_ACTION", } | { "type": "INSUFFICIENT_CHIPS", } | { "type": "INVALID_PAYMENT_SELECTION", } | { "type": "SETTLEMENT_PENDING", } | { "type": "PERSISTENCE_FAILED", } | { "type": "RATE_LIMITED", } | { "type": "INTERNAL", }>;
export type ProtocolVersion = DeepReadonly<1>;
export type RecipientView = DeepReadonly<{
/**
 *Wire field `player_id`.
 */
playerId: PlayerId,
/**
 *Wire field `own_cards`.
 */
ownCards: Array<VisibleCard>,
/**
 *Wire field `legal_actions`.
 */
legalActions: Array<LegalAction>, }>;
export type RestRequest = DeepReadonly<{ "type": "register",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `username`.
 */
username: string,
/**
 *Wire field `display_name`.
 */
displayName: string,
/**
 *Wire field `password`.
 */
password: string, } | { "type": "login",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `username`.
 */
username: string,
/**
 *Wire field `password`.
 */
password: string, } | { "type": "guest",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion, } | { "type": "logout",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion, } | { "type": "create_room",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId,
/**
 *Wire field `settings`.
 */
settings: RoomSettings,
/**
 *Wire field `password`.
 */
password: string | null,
/**
 *Wire field `hidden`.
 */
hidden?: boolean, } | { "type": "join_room",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId,
/**
 *Wire field `room_id`.
 */
roomId: RoomId,
/**
 *Wire field `password`.
 */
password: string | null,
/**
 *Wire field `buy_in`.
 */
buyIn: ChipAmount, } | { "type": "join_by_code",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId,
/**
 *Wire field `code`.
 */
code: string,
/**
 *Wire field `password`.
 */
password: string | null,
/**
 *Wire field `buy_in`.
 */
buyIn: ChipAmount | null, }>;
export type RestResponse = DeepReadonly<{ "type": "session",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `identity`.
 */
identity: SessionIdentity,
/**
 *Wire field `csrf_token`.
 */
csrfToken: string, } | { "type": "stats",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `stats`.
 */
stats: LifetimeStats, } | { "type": "rooms",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `snapshot`.
 */
snapshot: LobbySnapshot, } | { "type": "joined_room",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `room_id`.
 */
roomId: RoomId,
/**
 *Wire field `incarnation_id`.
 */
incarnationId: IncarnationId, } | { "type": "logged_out",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion, } | { "type": "error",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `error`.
 */
error: ProtocolError, }>;
export type ResultHoldView = DeepReadonly<{
/**
 *Wire field `hand_id`.
 */
handId: HandId,
/**
 *Wire field `deadline`.
 */
deadline: UnixMillis,
/**
 *Wire field `required_votes`.
 */
requiredVotes: OccupiedSeats,
/**
 *Wire field `voted_player_ids`.
 */
votedPlayerIds: Array<PlayerId>,
/**
 *Wire field `can_vote`.
 */
canVote: boolean, }>;
export type Revision = DeepReadonly<string & { readonly __brand: 'Revision' }>;
export type RoomAccess = DeepReadonly<{
/**
 *Wire field `code`.
 */
code: string,
/**
 *Wire field `hidden`.
 */
hidden: boolean,
/**
 *Wire field `locked`.
 */
locked: boolean, }>;
export type RoomAccessUpdate = DeepReadonly<{
/**
 *Wire field `hidden`.
 */
hidden: boolean,
/**
 *Wire field `password`.
 */
password: PasswordUpdate, }>;
export type RoomId = DeepReadonly<string & { readonly __brand: 'RoomId' }>;
export type RoomSettings = DeepReadonly<{
/**
 *Wire field `name`.
 */
name: string,
/**
 *Wire field `seats`.
 */
seats: SeatCount,
/**
 *Wire field `small_blind`.
 */
smallBlind: ChipAmount,
/**
 *Wire field `big_blind`.
 */
bigBlind: ChipAmount,
/**
 *Wire field `starting_stack`.
 */
startingStack: ChipAmount,
/**
 *Wire field `min_buy_in`.
 */
minBuyIn: ChipAmount,
/**
 *Wire field `max_buy_in`.
 */
maxBuyIn: ChipAmount,
/**
 *Wire field `timer`.
 */
timer: TurnTimer,
/**
 *Wire field `chip_mode`.
 */
chipMode: ChipMode,
/**
 *Wire field `visuals_enabled`.
 */
visualsEnabled: boolean, }>;
export type RoomSnapshot = DeepReadonly<{
/**
 *Wire field `room_id`.
 */
roomId: RoomId,
/**
 *Wire field `incarnation_id`.
 */
incarnationId: IncarnationId,
/**
 *Wire field `revision`.
 */
revision: Revision,
/**
 *Wire field `settings`.
 */
settings: RoomSettings,
/**
 *Wire field `access`.
 */
access: RoomAccess,
/**
 *Wire field `admin_id`.
 */
adminId: PlayerId,
/**
 *Wire field `seats`.
 */
seats: Array<SeatView>,
/**
 *Wire field `board`.
 */
board: Array<VisibleCard>,
/**
 *Wire field `pots`.
 */
pots: Array<PotView>,
/**
 *Wire field `phase`.
 */
phase: Phase,
/**
 *Wire field `pot_inventory`.
 */
potInventory: Array<ChipSelection> | null,
/**
 *Wire field `hand_id`.
 */
handId: HandId | null,
/**
 *Wire field `blinds`.
 */
blinds: BlindSeats | null,
/**
 *Wire field `turn`.
 */
turn: TurnView | null,
/**
 *Wire field `server_time`.
 */
serverTime: UnixMillis,
/**
 *Wire field `recipient`.
 */
recipient: RecipientView,
/**
 *Wire field `showdown_reveals`.
 */
showdownReveals: Array<ShowdownReveal>,
/**
 *Wire field `settlement`.
 */
settlement: SettlementStatus,
/**
 *Wire field `last_result`.
 */
lastResult: CommittedResult | null,
/**
 *Wire field `movements`.
 */
movements: Array<ChipMovement>,
/**
 *Wire field `result_hold`.
 */
resultHold: ResultHoldView | null, }>;
export type RoomSummary = DeepReadonly<{
/**
 *Wire field `room_id`.
 */
roomId: RoomId,
/**
 *Wire field `incarnation_id`.
 */
incarnationId: IncarnationId,
/**
 *Wire field `code`.
 */
code: string,
/**
 *Wire field `name`.
 */
name: string,
/**
 *Wire field `occupied_seats`.
 */
occupiedSeats: OccupiedSeats,
/**
 *Wire field `settings`.
 */
settings: RoomSettings,
/**
 *Wire field `locked`.
 */
locked: boolean,
/**
 *Wire field `phase`.
 */
phase: Phase, }>;
export type SeatCount = DeepReadonly<number & { readonly __brand: 'SeatCount' }>;
export type SeatIndex = DeepReadonly<number & { readonly __brand: 'SeatIndex' }>;
export type SeatStatus = DeepReadonly<{ "type": "waiting", } | { "type": "active", } | { "type": "folded", } | { "type": "all_in", } | { "type": "sitting_out", }>;
export type SeatView = DeepReadonly<{
/**
 *Wire field `player_id`.
 */
playerId: PlayerId,
/**
 *Wire field `seat_index`.
 */
seatIndex: SeatIndex,
/**
 *Wire field `display_name`.
 */
displayName: string,
/**
 *Wire field `guest`.
 */
guest: boolean,
/**
 *Wire field `connected`.
 */
connected: boolean,
/**
 *Wire field `status`.
 */
status: SeatStatus,
/**
 *Wire field `stack`.
 */
stack: ChipAmount,
/**
 *Wire field `street_commitment`.
 */
streetCommitment: ChipAmount,
/**
 *Wire field `hand_commitment`.
 */
handCommitment: ChipAmount,
/**
 *Wire field `inventory`.
 */
inventory: Array<ChipSelection> | null, }>;
export type ServerMessage = DeepReadonly<{ "type": "welcome",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `player_id`.
 */
playerId: PlayerId,
/**
 *Wire field `server_time`.
 */
serverTime: UnixMillis, } | { "type": "lobby_snapshot",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `part`.
 */
part: LobbyPart, } | { "type": "lobby_updated",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `part`.
 */
part: LobbyPart, } | { "type": "room_snapshot",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `snapshot`.
 */
snapshot: RoomSnapshot, } | { "type": "room_updated",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `change_kind`.
 */
changeKind: ChangeKind,
/**
 *Wire field `snapshot`.
 */
snapshot: RoomSnapshot, } | { "type": "command_result",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `command_id`.
 */
commandId: CommandId,
/**
 *Wire field `revision`.
 */
revision: Revision,
/**
 *Wire field `status`.
 */
status: CommandStatus, } | { "type": "room_closed",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `room_id`.
 */
roomId: RoomId,
/**
 *Wire field `incarnation_id`.
 */
incarnationId: IncarnationId,
/**
 *Wire field `revision`.
 */
revision: Revision, } | { "type": "error",
/**
 *Wire field `protocol_version`.
 */
protocolVersion: ProtocolVersion,
/**
 *Wire field `error`.
 */
error: ProtocolError, }>;
export type SessionIdentity = DeepReadonly<{ "type": "bootstrap", } | { "type": "guest",
/**
 *Wire field `player_id`.
 */
playerId: PlayerId,
/**
 *Wire field `display_name`.
 */
displayName: string, } | { "type": "registered",
/**
 *Wire field `player_id`.
 */
playerId: PlayerId,
/**
 *Wire field `user_id`.
 */
userId: UserId,
/**
 *Wire field `display_name`.
 */
displayName: string, }>;
export type SettlementStatus = DeepReadonly<{ "type": "none", } | { "type": "pending",
/**
 *Wire field `hand_id`.
 */
handId: HandId, } | { "type": "failed",
/**
 *Wire field `hand_id`.
 */
handId: HandId, } | { "type": "committed",
/**
 *Wire field `hand_id`.
 */
handId: HandId, }>;
export type ShowdownReveal = DeepReadonly<{
/**
 *Wire field `player_id`.
 */
playerId: PlayerId,
/**
 *Wire field `cards`.
 */
cards: Array<VisibleCard>,
/**
 *Wire field `category`.
 */
category: HandCategory, }>;
export type TurnId = DeepReadonly<string & { readonly __brand: 'TurnId' }>;
export type TurnTimer = DeepReadonly<{ "type": "seconds15", } | { "type": "seconds30", } | { "type": "seconds60", } | { "type": "custom",
/**
 *Wire field `seconds`.
 */
seconds: number, }>;
export type TurnView = DeepReadonly<{
/**
 *Wire field `turn_id`.
 */
turnId: TurnId,
/**
 *Wire field `player_id`.
 */
playerId: PlayerId,
/**
 *Wire field `deadline`.
 */
deadline: UnixMillis, }>;
export type UnixMillis = DeepReadonly<string & { readonly __brand: 'UnixMillis' }>;
export type UserId = DeepReadonly<string & { readonly __brand: 'UserId' }>;
export type VisibleCard = DeepReadonly<string & { readonly __brand: 'VisibleCard' }>;
