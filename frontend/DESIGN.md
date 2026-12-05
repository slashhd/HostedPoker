# OpenHoldem interface guidelines

## Account access

Center the access panel in a single column and place the app name above it.
Use the document as the only scroll container.

The heading identifies the current task. The form action is primary; switching between sign-in and registration and continuing as a guest are secondary. After entry, show the actual session identity and a sign-out action. Loading and recovery messages live in the panel. No decorative imagery or simulated poker controls.

Use the system font at 1rem for body text, 0.875rem for supporting text, and
2rem for headings. Space elements in 4px increments. Limit the access column
to 28rem. Buttons and fields share a 0.5rem radius and are at least 2.75rem
tall. Use neutral borders and a visible focus ring.

| Role | Light | Dark |
| --- | --- | --- |
| Page | `#f2f5f3` | `#101a16` |
| Panel and field | `#fff` | `#192822` |
| Text | `#15271e` | `#edf5ef` |
| Supporting text | `#485a50` | `#b9c9bf` |
| Control edge | `#718178` | `#84998c` |
| Action and focus | `#216449` | `#a9dfbc` |
| Action text | `#fff` | `#10231a` |
| Active action | `#164d36` | `#c6efd3` |
| Error text | `#922522` | `#ffb9b3` |

## Lobby and waiting table

Place the table list beside the entry forms on wide screens. On narrow screens,
stack the list above the forms. Keep scrolling on the document.

Keep the board between opposing seats in a compact grid on one tabletop.
Place the share code and seat count above the felt at every width. Keep player
names and controls in the layout flow.

Show the lobby title and signed-in name before the list of available tables,
then the forms for creating or joining a room. Make Create table the primary
action. Each room row shows its name, occupancy, stakes, and password
requirement. Reuse the sign-in form controls and focus treatment.

Show the room name and code first, followed by connection status, occupancy, seats, and board. Make Copy code the primary action in the waiting view. Return to the lobby after the server accepts Leave table. Show the real stacks, highlight the current player's seat, and keep empty seats and the undealt board visibly empty. Show betting controls during play when the server offers legal actions.

Felt is `#184c38` with a `#123729` rail, `#eff9f1` text and `#bfe3ce` supporting text. Empty board and seat outlines use `#81b397`. The room surfaces reuse the theme tokens above. The lobby is at most 72rem wide, the table 56rem. Use the existing 4px spacing scale and 44px controls. Lobby/table typography adds 1.25rem subheadings to the existing scale. The document is the only vertical scroller at both 390px and 1440px.

## Table settings and pieces

Group the table, blind, and buy-in fields in the page layout. Stack paired
fields on narrow screens. Create table and Save settings are the primary
actions in their forms. Show current settings below the felt. Offer Edit
settings to the administrator while they are seated alone before the first
hand. Disable a second save until the server responds.

Seat stacks use one labelled round chip per non-zero denomination and a separate exact count. The artwork hints at stack height with at most two edges; it never allocates one element per chip. Chip face assignments cycle through `#f0d89e`, `#bfe1f4`, `#eec5c2`, `#c5e3cc`, and `#d6c7f2`, each with dark `#172921` numerals. Numeric rooms keep the text balance and omit the artwork. Empty card places remain empty. Face cards use the felt's light ink colour as their background; red suits use `#922522` and black suits use `#123729` with readable rank and suit text.

## Playing a hand

Place the current action beside the player's cards and stack in a wrapping
control group below the felt. Show the stage, whose turn it is, and the
available actions in that order. Make Start hand or the default legal check
or call the primary button. Put fold, raise, and all-in beside it. Show the
input bounds and additional amount separately from the total bet. During
settlement, show a waiting message or a retry action. Publish results once
storage is confirmed.

Show the committed chips in a wrapping row below the board and the draft
wager in a separate row at the player's seat. Show Small Blind and Big Blind
beside the names of the seats assigned by the server. Under the board, list
the committed amount and indicate any uncalled amount it includes. With chip
graphics enabled, show the counts from the snapshot's pot inventory. On the
player's turn, use their chip faces as buttons with a minimum 44px hit area.
The draft shows selected counts, additional amount, total, and the Confirm
and Clear actions. Make Confirm primary while a selection is active. Clear
the draft when the turn changes.

## Player Stats

Fit the two Player Stats groups side by side when each has 20rem of space.
Stack them on narrower screens. Limit the view to 56rem with a 1.5rem group
gap. Use the document as the only scroll container.

Show the existing session identity in the lobby header. Offer Player Stats only to registered players outside a table; on the stats view, Back to lobby is the primary action in that slot. Keep the slot at least 9rem wide for both labels. Focus the Player Stats heading on entry and return focus to the header control on exit.

Read the title and lifetime scope first, then hands played, hands won, showdowns played and showdowns won in Hand activity, then net chips, chips gained, chips lost, biggest win and biggest loss in Chip results. Use description lists with tabular values in the lobby's panel treatment. Net is signed; gains and losses are magnitudes. Keep exact values readable when the rows wrap. No charts, rates, or decorative graphics.

Loading, failure with Retry, and the absence of saved hands each use one in-flow status panel. Explain that stats appear after a completed hand is saved. Use the saved single-hand records rather than inferring them from the totals. Reuse the page, panel, supporting text, action, error and focus tokens in both themes; no motion is needed.
