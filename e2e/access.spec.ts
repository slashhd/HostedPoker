import { randomBytes } from "node:crypto";
import { expect, test } from "@playwright/test";

const password = "Browser-test-password";

test("registers an account, restores its session, and signs back in after logout", async ({
  page,
}, artifacts) => {
  const username = `browser_${randomBytes(5).toString("hex")}`;
  await page.setViewportSize({ width: 1440, height: 960 });
  await page.emulateMedia({ colorScheme: "light" });
  await page.goto("/");
  await page.getByRole("button", { name: "Create an account" }).click();
  await page.screenshot({ path: artifacts.outputPath("registration-desktop.png") });
  await page.getByLabel("Username").fill(username);
  await page.getByLabel("Display name").fill("Browser Player");
  await page.getByLabel("Password").fill(password);
  await page.getByRole("button", { name: "Create account", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Poker lobby" })).toBeVisible();
  await expect(page.getByText("Registered account", { exact: true })).toBeVisible();

  await page.reload();
  await expect(page.getByText("Browser Player", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Sign out" }).click();
  await expect(page.getByRole("heading", { name: "Sign in", exact: true })).toBeVisible();
  await page.getByLabel("Username").fill(username);
  await page.getByLabel("Password").fill(password);
  await page.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(page.getByText("Browser Player", { exact: true })).toBeVisible();
});

test("restores the same guest identity until sign-out", async ({ page }, artifacts) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.emulateMedia({ colorScheme: "dark" });
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Sign in", exact: true })).toBeVisible();
  await page.screenshot({ path: artifacts.outputPath("sign-in-mobile.png") });
  await page.getByRole("button", { name: "Continue as guest" }).click();
  await expect(page.getByText("Guest session", { exact: true })).toBeVisible();
  const identity = page.getByText(/^Guest-/);
  await expect(identity).toBeVisible();
  const name = await identity.innerText();
  await page.reload();
  await expect(page.getByText(name, { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Sign out" }).click();
  await expect(page.getByRole("heading", { name: "Sign in", exact: true })).toBeVisible();
  await page.reload();
  await expect(page.getByRole("heading", { name: "Sign in", exact: true })).toBeVisible();
});

test("shows a credential rejection and leaves the sign-in form usable", async ({ page }) => {
  await page.goto("/");
  await page.getByLabel("Username").fill("missing_account");
  await page.getByLabel("Password").fill(password);
  await page.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(page.getByRole("alert")).toContainText("The username or password was not accepted");
  await expect(page.getByRole("button", { name: "Sign in", exact: true })).toBeEnabled();
  await expect(page.getByRole("heading", { name: "Poker lobby" })).toHaveCount(0);
});
