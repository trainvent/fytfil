import { expect, test } from "@playwright/test";

test("support is optional and reachable from the poster", async ({ page }) => {
  await page.goto("/");
  const support = page.getByRole("link", { name: "Unterstützen" });
  for (const [width, height] of [
    [320, 568],
    [740, 360],
    [1366, 768],
  ]) {
    await page.setViewportSize({ width, height });
    await expect(support).toBeInViewport({ ratio: 1 });
  }
  await support.click();
  await expect(page).toHaveURL(/\/donate$/);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    /Fytfil unterstützen/i,
  );
  const github = page.getByRole("link", { name: /GitHub Sponsors/i });
  const contact = page.getByRole("link", { name: /Kontakt aufnehmen/i });
  await expect(github).toHaveAttribute(
    "href",
    "https://github.com/sponsors/leonmarq",
  );
  await expect(contact).toHaveAttribute(
    "href",
    /^mailto:finance@trainvent\.com\?subject=.*Fytfil/,
  );
  await expect(page.getByRole("link", { name: /Quellcode/ })).toHaveAttribute(
    "href",
    "https://github.com/trainvent/fytfil",
  );
  for (const [width, height] of [
    [1366, 768],
    [740, 360],
    [320, 568],
  ]) {
    await page.setViewportSize({ width, height });
    expect(
      await page.evaluate(() => document.documentElement.scrollWidth),
    ).toBe(width);
    for (const link of [github, contact]) {
      await link.scrollIntoViewIfNeeded();
      await expect(link).toBeInViewport({ ratio: 1 });
    }
  }
  await page.getByRole("link", { name: /Zurück/ }).click();
  await expect(
    page.getByRole("link", { name: "Prototyp spielen" }),
  ).toBeVisible();
});
