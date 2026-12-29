import { expect, test } from "@playwright/test";

test("play through a campaign and return to the map", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.goto("/weltkarte");
  const button = (name: string) => page.getByRole("button", { name });
  await button("Spielregeln").click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await page.keyboard.press("Escape");
  await button("Kampagne starten").click();
  await expect(button("Städtetour")).toBeDisabled();
  const repeat = async (action: string, count: number) => {
    for (let turn = 0; turn < count; turn++) await button(action).click();
  };
  await expect(page.getByText("Jahr 1 / 30")).toBeVisible();
  await repeat("Streetfood", 2);
  await expect(button("New York 1 %")).toBeVisible();
  await repeat("Städtetour", 2);
  for (const name of ["New York", "Lagos"]) {
    await button(name).click();
    await button("Streetfood").click();
  }
  await button("Berlin").click();
  await repeat("Städtetour", 19);
  await button("Lagos").click();
  await repeat("Städtetour", 3);
  await button("Vancouver").click();
  await button("Streetfood").click();
  await expect(page.getByRole("dialog")).toContainText("Nach 29 Jahren");
  await expect(page.getByRole("dialog")).toContainText("Ziel erreicht!");
  await button("Noch mal spielen").click();
  await expect(button("Kampagne starten")).toBeVisible();
  expect(errors).toEqual([]);
});

test("navigate, zoom and restart on a phone", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 740 });
  await page.goto("/weltkarte");
  const button = (name: string) => page.getByRole("button", { name });
  await button("Vergrößern").click();
  await button("Zur Auswahl").click();
  await expect(button("Berlin")).toBeInViewport();
  await button("Nächste Stadt").click();
  await expect(button("Lagos")).toBeInViewport();
  await button("Kampagne starten").click();
  await button("Vegane Mensa").click();
  await expect(button("Vegane Mensa")).toBeDisabled();
  await button("Nächste Stadt").click();
  await expect(page.getByText(/noch niemand vegan/)).toBeVisible();
  await button("Neu starten").click();
  await page
    .getByRole("dialog")
    .getByRole("button", { name: "Neu starten" })
    .click();
  await expect(button("Kampagne starten")).toBeInViewport();
});
