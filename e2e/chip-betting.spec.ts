import { expect, test } from "@playwright/test";
import { proveCustomChipHoldings } from "./chip-betting-diversity";
import { proveExactChipPayout } from "./chip-betting-payout";

test(
  "two actual 5 chips stay separate in the pot and saved fold payout after reload",
  proveExactChipPayout,
);

test(
  "six custom denominations retain unrelated holdings through blinds and a wager with heads-up order after rotation",
  proveCustomChipHoldings,
);

test("physical chips respect minimum wagers and update the pot only after confirmation", async ({
  browser,
  page,
}, artifacts) => {
  await page.setViewportSize({ width: 1440, height: 1000 });
  await page.emulateMedia({ colorScheme: "dark" });
  const hostFrames: string[] = [];
  page.on("websocket", (socket) => {
    socket.on("framesent", ({ payload }) => hostFrames.push(payload.toString()));
  });
  await page.goto("/");
  await page.getByRole("button", { name: "Continue as guest" }).click();
  await page.getByLabel("Table name").fill("Chip confirmation");
  await page.getByLabel("Seats", { exact: true }).selectOption("2");
  await page.getByLabel("Small blind", { exact: true }).fill("10");
  await page.getByLabel("Big blind", { exact: true }).fill("20");
  await page.getByLabel("Turn timer").selectOption("seconds60");
  await page.getByLabel("Chip mode").selectOption("custom");
  await page.getByLabel("Chip value 1", { exact: true }).fill("1");
  await page.getByLabel("Count 1", { exact: true }).fill("0");
  await page.getByLabel("Chip value 2", { exact: true }).fill("5");
  await page.getByLabel("Count 2", { exact: true }).fill("400");
  await expect(page.getByLabel("Fixed buy-in")).toHaveText("2,000 chips");
  await page.getByRole("button", { name: "Create table", exact: true }).click();
  const code = await page.getByLabel("Invitation").getByLabel("Table code").innerText();

  const visitor = await browser.newContext({
    viewport: { width: 390, height: 844 },
    isMobile: true,
    hasTouch: true,
    colorScheme: "light",
  });
  try {
    const guest = await visitor.newPage();
    const guestFrames: string[] = [];
    guest.on("websocket", (socket) => {
      socket.on("framesent", ({ payload }) => guestFrames.push(payload.toString()));
    });
    await guest.goto(new URL("/", page.url()).href);
    await guest.getByRole("button", { name: "Continue as guest" }).click();
    await guest.getByLabel("Table code", { exact: true }).fill(code);
    await guest.getByRole("button", { name: "Join table", exact: true }).tap();
    await expect(guest.getByRole("heading", { name: "Chip confirmation" })).toBeVisible();
    await expect(page.getByText("2 of 2 seats occupied", { exact: false })).toBeVisible();
    await page.getByRole("button", { name: "Start hand", exact: true }).click();

    const players = [page, guest];
    for (const player of players) {
      await expect(player.getByRole("heading", { name: "Preflop", exact: true })).toBeVisible();
    }
    await page.screenshot({ path: artifacts.outputPath("preflop-desktop.png"), fullPage: true });
    await guest.screenshot({ path: artifacts.outputPath("preflop-mobile.png"), fullPage: true });
    for (const player of players) {
      await expect(player.getByText("Pot: 30 chips", { exact: true })).toBeVisible();
    }

    const call = { name: "Call 10", exact: true };
    await expect
      .poll(async () => {
        const visible = await Promise.all(
          players.map((player) => player.getByRole("button", call).isVisible()),
        );
        return visible.filter(Boolean).length;
      })
      .toBe(1);
    const smallBlind = (await page.getByRole("button", call).isVisible()) ? page : guest;
    const bigBlind = smallBlind === page ? guest : page;
    for (const player of players) {
      const own = player.getByRole("article", { name: "Your seat", exact: true });
      const opponent = player.getByRole("article", { name: "Opponent seat", exact: true });
      await expect(
        own.getByText(player === smallBlind ? "Small Blind" : "Big Blind", { exact: true }),
      ).toBeVisible();
      await expect(
        opponent.getByText(player === smallBlind ? "Big Blind" : "Small Blind", { exact: true }),
      ).toBeVisible();
      await expect(player.getByRole("list", { name: "Pot chips", exact: true })).toBeVisible();
      await expect(
        player.getByRole("list", { name: "Pot chips", exact: true }).getByRole("listitem"),
      ).toHaveText([/^5\s*×\s*6$/]);
      await expect(opponent.getByRole("button", { name: "Add 5 chip", exact: true })).toHaveCount(
        0,
      );
    }
    await expect(
      bigBlind.getByRole("button", { name: /^(Fold|Check|Call \d+|Confirm bet.*)$/ }),
    ).toHaveCount(0);

    await smallBlind.getByRole("button", call).click();
    await expect(bigBlind.getByRole("button", { name: "Check", exact: true })).toBeEnabled();
    await bigBlind.getByRole("button", { name: "Check", exact: true }).click();
    for (const player of players) {
      await expect(player.getByRole("heading", { name: "Flop", exact: true })).toBeVisible();
      await expect(player.getByText("Pot: 40 chips", { exact: true })).toBeVisible();
      await expect(
        player.getByRole("list", { name: "Pot chips", exact: true }).getByRole("listitem"),
      ).toHaveText([/^5\s*×\s*8$/]);
    }
    await expect(smallBlind.getByText("Your turn", { exact: true })).toBeVisible();
    await expect(
      bigBlind.getByRole("button", { name: /^(Fold|Check|Call \d+|Confirm bet.*)$/ }),
    ).toHaveCount(0);
    await expect(bigBlind.getByRole("button", { name: "Add 5 chip", exact: true })).toHaveCount(0);
    const own = smallBlind.getByRole("article", { name: "Your seat", exact: true });
    const addChip = own.getByRole("button", { name: "Add 5 chip", exact: true });
    await expect(addChip).toBeEnabled();
    const sent = smallBlind === page ? hostFrames : guestFrames;
    const sentBeforeSelection = sent.length;
    for (let count = 0; count < 3; count += 1) await addChip.click();
    await expect(
      smallBlind.getByRole("button", { name: "Confirm wager", exact: true }),
    ).toBeDisabled();
    await addChip.click();
    const confirm = smallBlind.getByRole("button", { name: /^Confirm bet(?:\s.*)?$/ });
    await expect(confirm).toBeEnabled();
    for (const player of players) {
      await expect(player.getByText("Pot: 40 chips", { exact: true })).toBeVisible();
      await expect(player.getByRole("article", { name: "Your seat", exact: true })).toContainText(
        "1,980 chips",
      );
      await expect(
        player.getByRole("list", { name: "Pot chips", exact: true }).getByRole("listitem"),
      ).toHaveText([/^5\s*×\s*8$/]);
    }
    expect(sent.length, "Selecting chips must not send a WebSocket command").toBe(
      sentBeforeSelection,
    );
    await page.screenshot({ path: artifacts.outputPath("selected-desktop.png"), fullPage: true });
    await guest.screenshot({ path: artifacts.outputPath("selected-mobile.png"), fullPage: true });
    expect(sent.length, "The wager must still be local before confirmation").toBe(
      sentBeforeSelection,
    );

    await confirm.click();
    await expect(bigBlind.getByRole("button", { name: "Call 20", exact: true })).toBeEnabled();
    expect(sent.length - sentBeforeSelection).toBe(1);
    const frame = sent[sentBeforeSelection];
    if (frame === undefined) throw new Error("Expected a confirmed wager frame");
    const command: unknown = JSON.parse(frame);
    expect(command).toMatchObject({
      type: "player_action",
      action: { type: "bet", toAmount: "20", paymentSelection: [{ denomination: "5", count: 4 }] },
    });
    for (const player of players) {
      await expect(player.getByText("Pot: 60 chips", { exact: true })).toBeVisible();
      await expect(
        player.getByRole("list", { name: "Pot chips", exact: true }).getByRole("listitem"),
      ).toHaveText([/^5\s*×\s*12$/]);
      const bettor = player.getByRole("article", {
        name: player === smallBlind ? "Your seat" : "Opponent seat",
        exact: true,
      });
      await expect(bettor).toContainText("1,960 chips");
      await expect(
        bettor.getByRole("list", { name: "Chip stacks", exact: true }).getByRole("listitem"),
      ).toHaveText([/^5\s*×\s*392$/]);
      await expect
        .poll(() =>
          player.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth),
        )
        .toBe(true);
    }
    await expect(smallBlind.getByRole("button", { name: /^Confirm bet/ })).toHaveCount(0);
    await expect(smallBlind.getByRole("button", { name: "Add 5 chip", exact: true })).toHaveCount(
      0,
    );
    await page.screenshot({ path: artifacts.outputPath("confirmed-desktop.png"), fullPage: true });
    await guest.screenshot({ path: artifacts.outputPath("confirmed-mobile.png"), fullPage: true });

    const raiseTo = bigBlind.getByLabel("Raise to", { exact: true });
    const raise = bigBlind.getByRole("button", { name: "Raise", exact: true });
    await expect(raiseTo).toHaveValue("40");
    await raiseTo.fill("39");
    await expect(raise).toBeDisabled();
    await raiseTo.fill("40");
    await raise.click();
    await expect(smallBlind.getByRole("button", { name: "Call 20", exact: true })).toBeEnabled();
    for (const player of players) {
      await expect(player.getByText("Pot: 100 chips", { exact: true })).toBeVisible();
    }
  } finally {
    await visitor.close();
  }
});
