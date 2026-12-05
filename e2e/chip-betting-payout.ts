import { type Browser, expect, type Page } from "@playwright/test";

function stackRows(player: Page, name = "Your seat") {
  return player
    .getByRole("article", { name, exact: true })
    .getByRole("list", { name: "Chip stacks", exact: true })
    .getByRole("listitem");
}

function potRows(player: Page) {
  return player.getByRole("list", { name: "Pot chips", exact: true }).getByRole("listitem");
}

export async function proveExactChipPayout({
  browser,
  page,
}: {
  readonly browser: Browser;
  readonly page: Page;
}): Promise<void> {
  const hostFrames: string[] = [];
  page.on("websocket", (socket) => {
    socket.on("framesent", ({ payload }) => hostFrames.push(payload.toString()));
  });
  await page.goto("/");
  await page.getByRole("button", { name: "Continue as guest" }).click();
  await page.getByLabel("Table name").fill("Exact chip payout");
  await page.getByLabel("Seats", { exact: true }).selectOption("2");
  await page.getByLabel("Small blind", { exact: true }).fill("1");
  await page.getByLabel("Big blind", { exact: true }).fill("2");
  await page.getByLabel("Turn timer").selectOption("seconds60");
  await page.getByLabel("Chip mode").selectOption("custom");
  await page.getByRole("button", { name: "Add denomination" }).click();
  const inventory = [
    { denomination: "1", count: "20" },
    { denomination: "5", count: "2" },
    { denomination: "10", count: "1" },
  ] as const;
  for (const [index, chip] of inventory.entries()) {
    await page.getByLabel(`Chip value ${index + 1}`, { exact: true }).fill(chip.denomination);
    await page.getByLabel(`Count ${index + 1}`, { exact: true }).fill(chip.count);
  }
  await expect(page.getByLabel("Fixed buy-in")).toHaveText("40 chips");
  await page.getByRole("button", { name: "Create table", exact: true }).click();
  const code = await page.getByLabel("Invitation").getByLabel("Table code").innerText();
  const visitor = await browser.newContext();
  try {
    const guest = await visitor.newPage();
    const guestFrames: string[] = [];
    guest.on("websocket", (socket) => {
      socket.on("framesent", ({ payload }) => guestFrames.push(payload.toString()));
    });
    await guest.goto(new URL("/", page.url()).href);
    await guest.getByRole("button", { name: "Continue as guest" }).click();
    await guest.getByLabel("Table code", { exact: true }).fill(code);
    await guest.getByRole("button", { name: "Join table", exact: true }).click();
    await expect(guest.getByRole("heading", { name: "Exact chip payout" })).toBeVisible();
    await expect(page.getByText("2 of 2 seats occupied", { exact: false })).toBeVisible();
    const players = [page, guest];
    for (const player of players) {
      await expect(stackRows(player)).toHaveText([/^1\s*×\s*20$/, /^5\s*×\s*2$/, /^10\s*×\s*1$/]);
    }
    await page.getByRole("button", { name: "Start hand", exact: true }).click();
    for (const player of players) {
      await expect(player.getByRole("heading", { name: "Preflop", exact: true })).toBeVisible();
      await expect(potRows(player)).toHaveText([/^1\s*×\s*3$/]);
    }
    const call = { name: "Call 1", exact: true };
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
    await smallBlind.getByRole("button", call).click();
    await bigBlind.getByRole("button", { name: "Check", exact: true }).click();
    for (const player of players) {
      await expect(player.getByRole("heading", { name: "Flop", exact: true })).toBeVisible();
      await expect(potRows(player)).toHaveText([/^1\s*×\s*4$/]);
      await expect(stackRows(player)).toHaveText([/^1\s*×\s*18$/, /^5\s*×\s*2$/, /^10\s*×\s*1$/]);
    }

    // One real 5 from each player is matched; neither blind consumed a 5 or a 10.
    for (const [bettor, action, pot] of [
      [smallBlind, "bet", [/^1\s*×\s*4$/]],
      [bigBlind, "call", [/^1\s*×\s*4$/, /^5\s*×\s*1$/]],
    ] as const) {
      await expect(bettor.getByText("Your turn", { exact: true })).toBeVisible();
      const sent = bettor === page ? hostFrames : guestFrames;
      const sentBeforeSelection = sent.length;
      await bettor.getByRole("button", { name: "Add 5 chip", exact: true }).click();
      const confirm = bettor.getByRole("button", {
        name: new RegExp(`^Confirm ${action}(?:\\s.*)?$`),
      });
      await expect(confirm).toBeEnabled();
      for (const player of players) {
        await expect(potRows(player)).toHaveText([...pot]);
      }
      await expect(bettor.getByRole("article", { name: "Your seat", exact: true })).toContainText(
        "38 chips",
      );
      expect(sent.length, "Chip selection stays local until confirmation").toBe(
        sentBeforeSelection,
      );
      await confirm.click();
      for (const player of players) {
        await expect(
          stackRows(player, player === bettor ? "Your seat" : "Opponent seat"),
        ).toHaveText([/^1\s*×\s*18$/, /^5\s*×\s*1$/, /^10\s*×\s*1$/]);
      }
    }
    for (const player of players) {
      await expect(player.getByRole("heading", { name: "Turn", exact: true })).toBeVisible();
      await expect(player.getByText("Pot: 14 chips", { exact: true })).toBeVisible();
      await expect(potRows(player)).toHaveText([/^1\s*×\s*4$/, /^5\s*×\s*2$/]);
      await expect(stackRows(player)).toHaveText([/^1\s*×\s*18$/, /^5\s*×\s*1$/, /^10\s*×\s*1$/]);
    }

    await smallBlind.getByRole("button", { name: "Check", exact: true }).click();
    await bigBlind.getByRole("button", { name: "Add 1 chip", exact: true }).click();
    await bigBlind.getByRole("button", { name: "Add 1 chip", exact: true }).click();
    await bigBlind.getByRole("button", { name: /^Confirm bet(?:\s.*)?$/ }).click();
    for (const player of players) {
      await expect(player.getByText("Pot: 16 chips", { exact: true })).toBeVisible();
      await expect(player.getByText("Includes 2 uncalled chips.", { exact: true })).toBeVisible();
      await expect(potRows(player)).toHaveText([/^1\s*×\s*6$/, /^5\s*×\s*2$/]);
      await expect(
        stackRows(player, player === bigBlind ? "Your seat" : "Opponent seat"),
      ).toHaveText([/^1\s*×\s*16$/, /^5\s*×\s*1$/, /^10\s*×\s*1$/]);
    }
    await smallBlind.getByRole("button", { name: "Fold", exact: true }).click();
    for (const player of players) {
      await expect(player.getByRole("region", { name: "Hand result saved" })).toBeVisible();
      await expect(player.getByRole("region", { name: "Hand result saved" })).toContainText(
        "+7 chips",
      );
      await expect(player.getByRole("region", { name: "Hand result saved" })).toContainText(
        "-7 chips",
      );
      // Winner: 16 ones + 2 refunded ones + 4 pot ones; 1 held five + 2 pot fives.
      // Synthesizing the 14-chip award as 10 + 4 ones would instead leave 1 five and 2 tens.
      const winner = player.getByRole("article", {
        name: player === bigBlind ? "Your seat" : "Opponent seat",
        exact: true,
      });
      await expect(winner).toContainText("47 chips");
      await expect(
        winner.getByRole("list", { name: "Chip stacks", exact: true }).getByRole("listitem"),
      ).toHaveText([/^1\s*×\s*22$/, /^5\s*×\s*3$/, /^10\s*×\s*1$/]);
      await expect(
        stackRows(player, player === smallBlind ? "Your seat" : "Opponent seat"),
      ).toHaveText([/^1\s*×\s*18$/, /^5\s*×\s*1$/, /^10\s*×\s*1$/]);
    }
    for (const player of players) {
      await player.reload();
      await expect(player.getByRole("region", { name: "Hand result saved" })).toBeVisible();
      await expect(
        stackRows(player, player === bigBlind ? "Your seat" : "Opponent seat"),
      ).toHaveText([/^1\s*×\s*22$/, /^5\s*×\s*3$/, /^10\s*×\s*1$/]);
      await expect(
        stackRows(player, player === smallBlind ? "Your seat" : "Opponent seat"),
      ).toHaveText([/^1\s*×\s*18$/, /^5\s*×\s*1$/, /^10\s*×\s*1$/]);
    }
  } finally {
    await visitor.close();
  }
}
