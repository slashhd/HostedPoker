import { expect, type Page, test } from "@playwright/test";

const tableName = "Invitation only";

async function openLobby(page: Page, url: string) {
  await page.goto(url);
  await page.getByRole("button", { name: "Continue as guest" }).click();
  await expect(page.getByRole("heading", { name: "Poker lobby" })).toBeVisible();
}

test("hidden password round shows a timed showdown and requires both skip votes", async ({
  page,
  browser,
  baseURL,
}, artifacts) => {
  if (!baseURL) throw new TypeError("Missing test server URL");
  await page.setViewportSize({ width: 1440, height: 960 });
  await page.emulateMedia({ colorScheme: "dark" });
  await openLobby(page, baseURL);
  const create = page.getByRole("region", { name: "Create a table" });
  await create.getByLabel("Table name").fill(tableName);
  await create.getByLabel("Turn timer").selectOption("custom");
  await create.getByLabel("Custom seconds (1–600)").fill("19");
  await create.getByLabel("Hide from lobby").check();
  await create.getByLabel("Table password (optional)").fill("original-password");
  await create.getByRole("button", { name: "Create table", exact: true }).click();
  const invitation = page.getByRole("region", { name: "Invitation" });
  const code = await invitation.getByLabel("Table code").innerText();
  const settings = page.getByRole("region", { name: "Table settings" });
  await expect(settings).toContainText("Hidden");
  await expect(settings).toContainText("Password required");
  await expect(settings).toContainText("19 seconds");
  await settings.getByRole("button", { name: "Edit settings" }).click();
  await settings.getByLabel("Table password", { exact: true }).selectOption("set");
  await expect(settings.getByLabel("New table password")).toHaveValue("");
  await settings.getByLabel("New table password").fill("replaced-password");
  await settings.getByLabel("Custom seconds (1–600)").fill("17");
  await settings.getByRole("button", { name: "Save settings" }).click();
  await expect(settings.getByRole("button", { name: "Save settings" })).toHaveCount(0);
  await expect(settings).toContainText("17 seconds");

  const visitor = await browser.newContext({
    viewport: { width: 390, height: 844 },
    isMobile: true,
    hasTouch: true,
  });
  try {
    const guest = await visitor.newPage();
    await openLobby(guest, baseURL);
    await expect(guest.getByText("No tables yet.", { exact: false })).toBeVisible();
    const join = guest.getByRole("region", { name: "Join by code" });
    await join.getByLabel("Table code").fill(code);
    await join.getByLabel("Table password (optional)").fill("original-password");
    await join.getByRole("button", { name: "Join table", exact: true }).click();
    await expect(guest.getByRole("alert")).toContainText("Enter the table's password");
    await join.getByLabel("Table password (optional)").fill("replaced-password");
    await join.getByRole("button", { name: "Join table", exact: true }).tap();
    await expect(guest.getByRole("heading", { name: tableName })).toBeVisible();
    const start = page.getByRole("button", { name: "Start hand", exact: true });
    await start.click();
    for (const player of [page, guest]) {
      await expect(player.getByRole("heading", { name: "Preflop", exact: true })).toBeVisible();
    }
    const small = (await page.getByRole("button", { name: "Call 10", exact: true }).isVisible())
      ? page
      : guest;
    const big = small === page ? guest : page;
    await small.getByRole("button", { name: "Call 10", exact: true }).click();
    await big.getByRole("button", { name: "Check", exact: true }).click();
    for (const street of ["Flop", "Turn", "River"]) {
      await expect(small.getByRole("heading", { name: street, exact: true })).toBeVisible();
      await expect(small.getByText("Your turn", { exact: true })).toBeVisible();
      await small.getByRole("button", { name: "Check", exact: true }).click();
      await big.getByRole("button", { name: "Check", exact: true }).click();
    }

    for (const player of [page, guest]) {
      await expect(
        player.getByRole("region", { name: "Community cards" }).getByRole("img"),
      ).toHaveCount(5);
      await expect(
        player.getByRole("region", { name: "Showdown cards" }).getByRole("img"),
      ).toHaveCount(2);
      await expect(player.getByRole("region", { name: "Hand result saved" })).toContainText(
        /Won \d+ chips/,
      );
      await expect(
        player.getByText(
          /^(High card|Pair|Two pair|Three of a kind|Straight|Flush|Full house|Four of a kind|Straight flush)$/,
        ),
      ).toHaveCount(2);
      await expect(player.getByText("0 / 2 voted to skip")).toBeVisible();
    }
    await expect(start).toHaveCount(0);
    await page.screenshot({ path: artifacts.outputPath("showdown-desktop.png"), fullPage: true });
    await guest.screenshot({ path: artifacts.outputPath("showdown-mobile.png"), fullPage: true });
    await page.getByRole("button", { name: "Skip result" }).click();
    await expect(guest.getByText("1 / 2 voted to skip")).toBeVisible();
    await expect(start).toHaveCount(0);
    await guest.getByRole("button", { name: "Skip result" }).tap();
    await expect(start).toBeEnabled();
  } finally {
    await visitor.close();
  }
});
