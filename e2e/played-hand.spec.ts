import { randomBytes } from "node:crypto";
import { expect, type Page, test } from "@playwright/test";

async function register(page: Page, url: string, displayName: string): Promise<void> {
  await page.goto(url);
  await page.getByRole("button", { name: "Create an account" }).click();
  await page.getByLabel("Username").fill(`holdem_${randomBytes(5).toString("hex")}`);
  await page.getByLabel("Display name").fill(displayName);
  await page.getByLabel("Password").fill("Browser-test-password");
  await page.getByRole("button", { name: "Create account", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Poker lobby" })).toBeVisible();
}

test("two browsers play a hand and show saved lifetime stats with exact net extrema", async ({
  page,
  browser,
  baseURL,
}, artifacts) => {
  if (!baseURL) throw new TypeError("A local server URL is required");
  await page.setViewportSize({ width: 1440, height: 960 });
  await page.emulateMedia({ colorScheme: "dark" });
  await register(page, baseURL, "Jamie");
  await page.getByLabel("Table name").fill("First live hand");
  await page.getByLabel("Chip mode").selectOption("numeric");
  await page.getByRole("button", { name: "Create table", exact: true }).click();
  const code = await page.getByLabel("Invitation").getByLabel("Table code").innerText();

  const visitor = await browser.newContext({
    viewport: { width: 390, height: 844 },
    isMobile: true,
    hasTouch: true,
    colorScheme: "light",
  });
  try {
    const second = await visitor.newPage();
    await register(second, baseURL, "Alex");
    await second.getByLabel("Table code", { exact: true }).fill(code);
    await second.getByRole("button", { name: "Join table", exact: true }).tap();
    await expect(second.getByRole("heading", { name: "First live hand" })).toBeVisible();
    await page.getByRole("button", { name: "Start hand", exact: true }).click();

    const players = [page, second];
    for (const player of players) {
      await expect(player.getByRole("heading", { name: "Preflop", exact: true })).toBeVisible();
      await expect(player.getByRole("region", { name: "Your cards" }).getByRole("img")).toHaveCount(
        2,
      );
      await expect(
        player.getByRole("article", { name: "Opponent seat" }).getByRole("img"),
      ).toHaveCount(0);
      const response = await player.request.get("/api/v1/me/stats");
      expect(response.ok()).toBe(true);
      expect(await response.json()).toMatchObject({ type: "stats", stats: { handsPlayed: "0" } });
    }

    const call = { name: "Call 10", exact: true };
    const smallBlind = (await page.getByRole("button", call).isVisible()) ? page : second;
    const bigBlind = smallBlind === page ? second : page;
    await smallBlind.getByRole("button", call).click();
    await bigBlind.getByRole("button", { name: "Check", exact: true }).click();
    for (const player of players) {
      await expect(player.getByRole("heading", { name: "Flop", exact: true })).toBeVisible();
      await expect(
        player.getByRole("region", { name: "Community cards" }).getByRole("img"),
      ).toHaveCount(3);
    }
    expect(await second.evaluate(() => document.documentElement.scrollWidth)).toBe(390);
    await page.screenshot({ path: artifacts.outputPath("flop-desktop.png"), fullPage: true });
    await second.screenshot({ path: artifacts.outputPath("flop-mobile.png"), fullPage: true });

    await smallBlind.getByLabel("Bet to").fill("19");
    await expect(smallBlind.getByRole("button", { name: "Bet", exact: true })).toBeDisabled();
    await smallBlind.getByLabel("Bet to").fill("20");
    await smallBlind.getByRole("button", { name: "Bet", exact: true }).click();
    await bigBlind.getByRole("button", { name: "Fold", exact: true }).click();

    for (const player of players) {
      const result = player.getByRole("region", { name: "Hand result saved" });
      await expect(result).toContainText("+20 chips");
      await expect(result).toContainText("-20 chips");
      const response = await player.request.get("/api/v1/me/stats");
      expect(response.ok()).toBe(true);
      expect(await response.json()).toMatchObject({
        type: "stats",
        stats: {
          handsPlayed: "1",
          biggestWin: player === smallBlind ? "20" : "0",
          biggestLoss: player === bigBlind ? "20" : "0",
        },
      });
    }
    await expect(smallBlind.getByRole("article", { name: "Your seat" })).toContainText(
      "2,020 chips",
    );
    await expect(bigBlind.getByRole("article", { name: "Your seat" })).toContainText("1,980 chips");
    await page.screenshot({ path: artifacts.outputPath("saved-hand.png"), fullPage: true });
    await second.reload();
    await expect(second.getByRole("heading", { name: "Hand result saved" })).toBeVisible();
    for (const player of players) {
      await player.getByRole("button", { name: "Leave table" }).click();
      await expect(player.getByRole("heading", { name: "Poker lobby" })).toBeVisible();
      await player.getByRole("button", { name: "Player Stats", exact: true }).click();
      await expect(
        player.getByRole("heading", { name: "Player Stats", exact: true }),
      ).toBeVisible();
      const winner = player === smallBlind;
      const metrics = [
        ["Hands played", "1"],
        ["Hands won", winner ? "1" : "0"],
        ["Showdowns played", "0"],
        ["Showdowns won", "0"],
        ["Net chips", winner ? "+20" : "-20"],
        ["Chips gained", winner ? "20" : "0"],
        ["Chips lost", winner ? "0" : "20"],
        ["Biggest win", winner ? "20" : "0"],
        ["Biggest loss", winner ? "0" : "20"],
      ] as const;
      for (const [label, value] of metrics) {
        await expect(
          player.getByText(label, { exact: true }).locator("..").locator("dd"),
        ).toHaveText(value);
      }
      const width = player === page ? 1440 : 390;
      expect(await player.evaluate(() => document.documentElement.scrollWidth)).toBe(width);
      await player.screenshot({
        path: artifacts.outputPath(player === page ? "stats-desktop.png" : "stats-mobile.png"),
        fullPage: true,
      });
    }
  } finally {
    await visitor.close();
  }
});
