import { expect, test } from "@playwright/test";

test("foundation React entry mounts without browser errors", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });

  await page.goto("/");

  await expect(page.getByRole("main").getByText("OpenHoldem", { exact: true })).toBeVisible();
  await expect(page.getByRole("main")).toHaveAttribute("data-protocol-version", "1");
  await expect(page).toHaveTitle("OpenHoldem");
  expect(errors).toEqual([]);
});
