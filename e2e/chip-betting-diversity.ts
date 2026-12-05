import { type Browser, expect, type Locator, type Page } from "@playwright/test";

const template = [
  { denomination: "1", count: "100" },
  { denomination: "5", count: "20" },
  { denomination: "25", count: "7" },
  { denomination: "100", count: "6" },
  { denomination: "500", count: "5" },
  { denomination: "1000", count: "4" },
] as const;

type Holding = {
  readonly rows: Locator;
  readonly before: readonly string[];
};

async function expectPreserved(holdings: readonly Holding[]): Promise<void> {
  for (const { rows, before } of holdings) await expect(rows).toHaveText([...before]);
}

async function expectBlindRoles(smallBlind: Page, bigBlind: Page): Promise<void> {
  for (const player of [smallBlind, bigBlind]) {
    await expect(
      player
        .getByRole("article", { name: "Your seat", exact: true })
        .getByText(player === smallBlind ? "Small Blind" : "Big Blind", { exact: true }),
    ).toBeVisible();
    await expect(
      player
        .getByRole("article", { name: "Opponent seat", exact: true })
        .getByText(player === smallBlind ? "Big Blind" : "Small Blind", { exact: true }),
    ).toBeVisible();
  }
}

export async function proveCustomChipHoldings({
  browser,
  page,
}: {
  readonly browser: Browser;
  readonly page: Page;
}): Promise<void> {
  await page.goto("/");
  await page.getByRole("button", { name: "Continue as guest" }).click();
  await page.getByLabel("Table name").fill("Six denomination holdings");
  await page.getByLabel("Seats", { exact: true }).selectOption("2");
  await page.getByLabel("Small blind", { exact: true }).fill("10");
  await page.getByLabel("Big blind", { exact: true }).fill("20");
  await page.getByLabel("Turn timer").selectOption("seconds60");
  await page.getByLabel("Chip mode").selectOption("custom");
  for (const [index, chip] of template.entries()) {
    if (index >= 2) await page.getByRole("button", { name: "Add denomination" }).click();
    await page.getByLabel(`Chip value ${index + 1}`, { exact: true }).fill(chip.denomination);
    await page.getByLabel(`Count ${index + 1}`, { exact: true }).fill(chip.count);
  }
  await expect(page.getByLabel("Fixed buy-in")).toHaveText("7,475 chips");
  await page.getByRole("button", { name: "Create table", exact: true }).click();
  const code = await page.getByLabel("Invitation").getByLabel("Table code").innerText();
  const visitor = await browser.newContext();
  try {
    const guest = await visitor.newPage();
    await guest.goto(new URL("/", page.url()).href);
    await guest.getByRole("button", { name: "Continue as guest" }).click();
    await guest.getByLabel("Table code", { exact: true }).fill(code);
    await guest.getByRole("button", { name: "Join table", exact: true }).click();
    await expect(guest.getByRole("heading", { name: "Six denomination holdings" })).toBeVisible();
    await expect(page.getByText("2 of 2 seats occupied", { exact: false })).toBeVisible();

    const players = [page, guest];
    const holdings: Holding[] = [];
    for (const player of players) {
      for (const name of ["Your seat", "Opponent seat"]) {
        const rows = player
          .getByRole("article", { name, exact: true })
          .getByRole("list", { name: "Chip stacks", exact: true })
          .getByRole("listitem");
        await expect(rows).toHaveText(
          template.map((chip) => new RegExp(`^${chip.denomination}\\s*×\\s*${chip.count}$`)),
        );
        // These positive holdings exceed every payment below. Zero-row rendering
        // and the automatic choice between unit and five-value chips are irrelevant.
        const largeRows = rows.filter({ hasText: /^(?:25|100|500|1000)\s*×/ });
        holdings.push({ rows: largeRows, before: await largeRows.allTextContents() });
      }
    }

    await page.getByRole("button", { name: "Start hand", exact: true }).click();
    for (const player of players) {
      await expect(player.getByRole("heading", { name: "Preflop", exact: true })).toBeVisible();
      await expect(player.getByText("Pot: 30 chips", { exact: true })).toBeVisible();
    }
    await expectPreserved(holdings);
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
    await expectBlindRoles(smallBlind, bigBlind);
    await expect(bigBlind.getByText("Your turn", { exact: true })).toHaveCount(0);
    await smallBlind.getByRole("button", call).click();
    await bigBlind.getByRole("button", { name: "Check", exact: true }).click();
    for (const player of players) {
      await expect(player.getByRole("heading", { name: "Flop", exact: true })).toBeVisible();
      await expect(player.getByText("Pot: 40 chips", { exact: true })).toBeVisible();
    }
    await expectBlindRoles(smallBlind, bigBlind);
    await expect(smallBlind.getByText("Your turn", { exact: true })).toBeVisible();
    await expect(bigBlind.getByText("Your turn", { exact: true })).toHaveCount(0);
    await expectPreserved(holdings);

    const addFive = smallBlind
      .getByRole("article", { name: "Your seat", exact: true })
      .getByRole("button", { name: "Add 5 chip", exact: true });
    for (let count = 0; count < 4; count += 1) await addFive.click();
    await smallBlind.getByRole("button", { name: /^Confirm bet(?:\s.*)?$/ }).click();
    await expect(bigBlind.getByRole("button", { name: "Call 20", exact: true })).toBeEnabled();
    for (const player of players) {
      await expect(player.getByText("Pot: 60 chips", { exact: true })).toBeVisible();
    }
    await expectPreserved(holdings);

    await bigBlind.getByRole("button", { name: "Fold", exact: true }).click();
    for (const player of players) {
      await expect(player.getByRole("region", { name: "Hand result saved" })).toBeVisible();
      await player.getByRole("button", { name: "Skip result" }).click();
    }
    await page.getByRole("button", { name: "Start hand", exact: true }).click();
    for (const player of players) {
      await expect(player.getByRole("heading", { name: "Preflop", exact: true })).toBeVisible();
    }
    await expectBlindRoles(bigBlind, smallBlind);
    await expect(bigBlind.getByRole("button", call)).toBeEnabled();
    await expect(smallBlind.getByText("Your turn", { exact: true })).toHaveCount(0);
    await bigBlind.getByRole("button", call).click();
    await smallBlind.getByRole("button", { name: "Check", exact: true }).click();
    for (const player of players) {
      await expect(player.getByRole("heading", { name: "Flop", exact: true })).toBeVisible();
    }
    await expectBlindRoles(bigBlind, smallBlind);
    await expect(bigBlind.getByText("Your turn", { exact: true })).toBeVisible();
    await expect(smallBlind.getByText("Your turn", { exact: true })).toHaveCount(0);
  } finally {
    await visitor.close();
  }
}
