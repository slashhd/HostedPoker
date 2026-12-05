import { expect, type Page, test } from "@playwright/test";

async function expectTurn(players: readonly Page[], actor: Page): Promise<void> {
  const name = await actor
    .getByRole("article", { name: "Your seat" })
    .locator("strong")
    .innerText();
  for (const player of players) {
    await expect(
      player.getByText(player === actor ? "Your turn" : `Waiting for ${name}`, { exact: true }),
    ).toBeVisible();
    if (player !== actor) {
      await expect(player.getByRole("button", { name: "Fold", exact: true })).toHaveCount(0);
    }
  }
}

test("three players act SB then BB then remaining player preflop and SB first on flop", async ({
  page,
  browser,
  baseURL,
}) => {
  if (!baseURL) throw new TypeError("A local server URL is required");
  const secondContext = await browser.newContext();
  const thirdContext = await browser.newContext();
  try {
    const second = await secondContext.newPage();
    const third = await thirdContext.newPage();
    const players = [page, second, third];
    for (const player of players) {
      await player.goto(baseURL);
      await player.getByRole("button", { name: "Continue as guest" }).click();
      await expect(player.getByRole("heading", { name: "Poker lobby" })).toBeVisible();
    }
    await page.getByLabel("Table name").fill("Three-player blind order");
    await page.getByLabel("Seats", { exact: true }).selectOption("3");
    await page.getByLabel("Chip mode").selectOption("numeric");
    await page.getByRole("button", { name: "Create table", exact: true }).click();
    const code = await page.getByLabel("Invitation").getByLabel("Table code").innerText();
    for (const player of [second, third]) {
      await player.getByLabel("Table code", { exact: true }).fill(code);
      await player.getByRole("button", { name: "Join table", exact: true }).click();
      await expect(player.getByRole("heading", { name: "Three-player blind order" })).toBeVisible();
    }
    await expect(page.getByRole("status").filter({ hasText: "3 of" })).toBeVisible();
    await page.getByRole("button", { name: "Start hand", exact: true }).click();

    const seats = [];
    for (const player of players) {
      await expect(player.getByRole("heading", { name: "Preflop", exact: true })).toBeVisible();
      const own = player.getByRole("article", { name: "Your seat" });
      seats.push({
        player,
        small: await own.getByText("Small Blind", { exact: true }).count(),
        big: await own.getByText("Big Blind", { exact: true }).count(),
      });
    }
    expect(seats.filter((seat) => seat.small === 1)).toHaveLength(1);
    expect(seats.filter((seat) => seat.big === 1)).toHaveLength(1);
    const small = seats.find((seat) => seat.small === 1)?.player;
    const big = seats.find((seat) => seat.big === 1)?.player;
    const remaining = seats.find((seat) => seat.small === 0 && seat.big === 0)?.player;
    if (!small || !big || !remaining)
      throw new TypeError("Expected three distinct blind positions");

    await expectTurn(players, small);
    await small.getByRole("button", { name: "Call 10", exact: true }).click();
    await expectTurn(players, big);
    await big.getByRole("button", { name: "Check", exact: true }).click();
    await expectTurn(players, remaining);
    await remaining.getByRole("button", { name: "Call 20", exact: true }).click();

    for (const player of players) {
      await expect(player.getByRole("heading", { name: "Flop", exact: true })).toBeVisible();
      await expect(
        player.getByRole("region", { name: "Community cards" }).getByRole("img"),
      ).toHaveCount(3);
    }
    await expect(small.getByRole("article", { name: "Your seat" })).toContainText("Small Blind");
    await expect(big.getByRole("article", { name: "Your seat" })).toContainText("Big Blind");
    await expectTurn(players, small);
    await expect(small.getByRole("button", { name: "Check", exact: true })).toBeEnabled();
  } finally {
    await secondContext.close();
    await thirdContext.close();
  }
});
