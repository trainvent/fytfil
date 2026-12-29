import { expect, test } from "@playwright/test";

test("the poster fills the viewport and launches the Bevy globe", async ({
  page,
}) => {
  await page.goto("/");
  await expect(page).toHaveTitle("Fytfil – Mach die Welt grün");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Mach die Welt grün.",
  );
  await expect(page.getByText(/für Veganismus zu gewinnen/)).toBeVisible();
  const launch = page.getByRole("link", { name: "Prototyp spielen" });
  await expect(launch).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
  for (const [width, height] of [
    [320, 568],
    [390, 844],
    [740, 360],
    [768, 1024],
    [1366, 768],
    [2560, 1080],
  ]) {
    await page.setViewportSize({ width, height });
    await expect(launch).toBeInViewport({ ratio: 1 });
    await expect(
      page.getByRole("button", { name: "So spielst du" }),
    ).toBeInViewport({ ratio: 1 });
    await expect(page.getByRole("main")).toHaveCSS("height", height + "px");
  }
  await page.getByRole("button", { name: "Animation anhalten" }).click();
  await expect(
    page.getByRole("button", { name: "Animation fortsetzen" }),
  ).toBeVisible();
  await page.getByRole("button", { name: "Vollbild", exact: true }).click();
  await page.getByRole("button", { name: "Vollbild verlassen" }).click();
  await page.setViewportSize({ width: 1280, height: 800 });
  const wasm = page.waitForResponse("**/fytfil_bg.wasm");
  await launch.click();
  await expect(page).toHaveURL(/\/prototyp$/);
  expect((await wasm).ok()).toBe(true);
  const game = page.frameLocator("iframe");
  const canvas = game.locator("#game");
  await expect(canvas).toBeVisible();
  await expect(game.getByRole("status")).toHaveCount(0, { timeout: 15000 });
  await expect(canvas).toBeFocused();
  await expect(canvas).toHaveCSS("width", "1280px");
  await expect(canvas).toHaveCSS("height", "800px");
});

test("without WebGL the flat map opens before downloading the game", async ({
  page,
}) => {
  const wasm: string[] = [];
  page.on("request", (request) => {
    if (request.url().endsWith(".wasm")) wasm.push(request.url());
  });
  await page.addInitScript(() => {
    const original = HTMLCanvasElement.prototype.getContext;
    HTMLCanvasElement.prototype.getContext = new Proxy(original, {
      apply(target, canvas, args) {
        if (args[0] === "webgl2") return null;
        return Reflect.apply(target, canvas, args);
      },
    });
  });
  await page.goto("/prototyp");
  await expect(page).toHaveURL(/\/weltkarte$/);
  expect(wasm).toEqual([]);
  await expect(
    page.getByRole("button", { name: "Kampagne starten" }),
  ).toBeVisible();
});

test("the mobile guide opens the flat map if the globe download fails", async ({
  page,
}) => {
  await page.setViewportSize({ width: 360, height: 740 });
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("/");
  await expect(
    page.getByRole("button", { name: "Animation anhalten" }),
  ).toHaveCount(0);
  const guide = page.getByRole("button", { name: "So spielst du" });
  await guide.click();
  const dialog = page.getByRole("dialog");
  await expect(dialog).toContainText("Wähle deine Startstadt");
  await dialog.getByRole("button", { name: "Weiter" }).click();
  await expect(dialog).toContainText("Plane deine Kampagne");
  await page.keyboard.press("ArrowRight");
  await expect(dialog).toContainText("Erreiche neue Kontinente");
  await expect(dialog.getByRole("img")).toHaveJSProperty("complete", true);
  await page.route("**/fytfil_bg.wasm", (route) => route.abort());
  await dialog.getByRole("link", { name: "Prototyp spielen" }).click();
  await expect(
    page.getByRole("button", { name: "Kampagne starten" }),
  ).toBeVisible();
});
