import { expect, test } from "@playwright/test";

test("two guests see the same live table and can return to the lobby", async ({
  page,
  browser,
}, artifacts) => {
  await page.setViewportSize({ width: 1440, height: 960 });
  await page.emulateMedia({ colorScheme: "dark" });
  await page.goto("/");
  await page.getByRole("button", { name: "Continue as guest" }).click();
  await expect(page.getByRole("heading", { name: "Poker lobby" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Refresh" })).toBeEnabled();
  await page.screenshot({ path: artifacts.outputPath("lobby-desktop.png"), fullPage: true });

  const tableName = "Riverside Heads-up";
  await page.getByLabel("Table name").fill(tableName);
  await page.getByLabel("Table name").press("Enter");
  await expect(page.getByRole("heading", { name: tableName })).toBeVisible();
  await expect(page.getByText("1 of 2 seats occupied", { exact: false })).toBeVisible();
  const code = await page.getByLabel("Invitation").getByLabel("Table code").innerText();

  const second = await browser.newContext({
    viewport: { width: 390, height: 844 },
    isMobile: true,
    hasTouch: true,
    colorScheme: "light",
  });
  try {
    const guest = await second.newPage();
    await guest.goto(new URL("/", page.url()).href);
    await guest.getByRole("button", { name: "Continue as guest" }).click();
    await expect(guest.getByText(tableName, { exact: true })).toBeVisible();
    await expect(guest.getByText("1/2 seats · 10/20 blinds")).toBeVisible();
    await guest.screenshot({ path: artifacts.outputPath("lobby-mobile.png"), fullPage: true });
    await guest.getByLabel("Table code", { exact: true }).fill(code);
    await guest.getByRole("button", { name: "Join table", exact: true }).tap();
    await expect(guest.getByText("2 of 2 seats occupied", { exact: false })).toBeVisible();
    await expect(page.getByText("2 of 2 seats occupied", { exact: false })).toBeVisible();
    const guestName = await guest
      .getByRole("article", { name: "Your seat" })
      .locator("strong")
      .innerText();
    const hostName = await page
      .getByRole("article", { name: "Your seat" })
      .locator("strong")
      .innerText();
    expect(guestName).not.toBe(hostName);
    await expect(page.getByRole("article", { name: "Opponent seat" })).toContainText(guestName);
    await expect(guest.getByRole("article", { name: "Opponent seat" })).toContainText(hostName);
    await expect(guest.getByRole("article", { name: "Your seat" })).toContainText("2,000 chips");
    await expect(guest.getByText("Pot: 0 chips", { exact: true })).toBeVisible();
    await expect(guest.getByRole("button", { name: "Start hand" })).toHaveCount(0);
    expect(await guest.evaluate(() => document.documentElement.scrollWidth)).toBe(390);
    await page.screenshot({ path: artifacts.outputPath("table-desktop.png"), fullPage: true });
    await guest.screenshot({ path: artifacts.outputPath("table-mobile.png"), fullPage: true });

    await guest.reload();
    await expect(guest.getByRole("article", { name: "Your seat" })).toContainText(guestName);
    await guest.getByRole("button", { name: "Leave table" }).tap();
    await expect(guest.getByRole("heading", { name: "Poker lobby" })).toBeVisible();
    await expect(page.getByText("1 of 2 seats occupied", { exact: false })).toBeVisible();
  } finally {
    await second.close();
  }

  await page.getByRole("button", { name: "Leave table" }).click();
  await expect(page.getByRole("heading", { name: "Poker lobby" })).toBeVisible();
  await page.getByRole("button", { name: "Sign out" }).click();
  await expect(page.getByRole("heading", { name: "Sign in" })).toBeVisible();
});
