import { expect, test } from "@playwright/test";

test("host configures and edits a table before a guest joins with real chip stacks", async ({
  browser,
  page,
}, artifacts) => {
  await page.setViewportSize({ width: 1440, height: 1000 });
  await page.emulateMedia({ colorScheme: "dark" });
  await page.goto("/");
  await page.getByRole("button", { name: "Continue as guest" }).click();
  await page.getByLabel("Table name").fill("Oak Street");
  await page.getByLabel("Seats", { exact: true }).selectOption("4");
  await page.getByLabel("Small blind", { exact: true }).fill("25");
  await page.getByLabel("Big blind", { exact: true }).fill("50");
  await page.getByLabel("Chip mode").selectOption("automatic");
  await page.getByRole("button", { name: "Create table", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Oak Street" })).toBeVisible();
  await expect(page.getByText("1 of 4 seats occupied", { exact: false })).toBeVisible();
  const own = page.getByRole("article", { name: "Your seat" });
  await expect(own.getByRole("list", { name: "Chip stacks" })).toBeVisible();

  await page.getByRole("button", { name: "Edit settings" }).click();
  await expect(page.getByLabel("Big blind", { exact: true })).toHaveValue("50");
  await page.getByLabel("Table name").fill("Oak Street Evening");
  await page.getByLabel("Starting stack").fill("2500");
  await page.getByLabel("Turn timer").selectOption("seconds60");
  await page.screenshot({ path: artifacts.outputPath("settings-desktop.png"), fullPage: true });
  await page.getByRole("button", { name: "Save settings" }).click();
  await expect(page.getByRole("heading", { name: "Oak Street Evening" })).toBeVisible();
  await expect(own).toContainText("2,500 chips");
  await expect(page.getByRole("button", { name: "Save settings" })).toHaveCount(0);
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
    await guest.getByLabel("Table code", { exact: true }).fill(code);
    await guest.getByRole("button", { name: "Join table", exact: true }).tap();
    await expect(guest.getByRole("heading", { name: "Oak Street Evening" })).toBeVisible();
    await expect(guest.getByText("2 of 4 seats occupied", { exact: false })).toBeVisible();
    await expect(guest.getByRole("article", { name: "Your seat" })).toContainText("2,500 chips");
    await expect(
      guest
        .getByRole("article", { name: "Opponent seat" })
        .getByRole("list", { name: "Chip stacks" }),
    ).toBeVisible();
    await expect(guest.getByRole("button", { name: "Edit settings" })).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Edit settings" })).toHaveCount(0);
    expect(await guest.evaluate(() => document.documentElement.scrollWidth)).toBe(390);
    await page.screenshot({ path: artifacts.outputPath("chips-desktop.png"), fullPage: true });
    await guest.screenshot({ path: artifacts.outputPath("chips-mobile.png"), fullPage: true });
    await guest.getByRole("button", { name: "Leave table" }).tap();
    await expect(guest.getByRole("heading", { name: "Poker lobby" })).toBeVisible();
  } finally {
    await second.close();
  }
  await page.getByRole("button", { name: "Leave table" }).click();
  await expect(page.getByRole("heading", { name: "Poker lobby" })).toBeVisible();
});

test("custom counts set the fixed buy-in and numbers-only mode hides stacks", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Continue as guest" }).click();
  await page.getByLabel("Table name").fill("Custom Practice");
  await page.getByLabel("Chip mode").selectOption("custom");
  await page.getByLabel("Chip value 2").fill("1");
  await page.getByRole("button", { name: "Create table", exact: true }).click();
  await expect(page.getByRole("alert")).toContainText("different positive chip values");

  await page.getByLabel("Count 1").fill("0");
  await page.getByLabel("Chip value 2").fill("3");
  await page.getByLabel("Count 2").fill("800");
  await expect(page.getByLabel("Fixed buy-in")).toHaveText("2,400 chips");
  await page.getByRole("button", { name: "Create table", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Custom Practice" })).toBeVisible();
  const seat = page.getByRole("article", { name: "Your seat" });
  const stacks = seat.getByRole("list", { name: "Chip stacks" });
  await expect(stacks.getByRole("listitem")).toHaveCount(1);
  await expect(stacks.getByRole("listitem")).toHaveText("3× 800");
  await expect(page.getByRole("region", { name: "Table settings" })).toContainText("2,400 – 2,400");

  await page.getByRole("button", { name: "Edit settings" }).click();
  await page.getByLabel("Chip mode").selectOption("numeric");
  await page.getByRole("button", { name: "Save settings" }).click();
  await expect(page.getByRole("region", { name: "Table settings" })).toContainText("Numbers only");
  await expect(stacks).toHaveCount(0);
  await expect(seat).toContainText("2,400 chips");
  await page.getByRole("button", { name: "Leave table" }).click();
  await expect(page.getByRole("heading", { name: "Poker lobby" })).toBeVisible();
});
