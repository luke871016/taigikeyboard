// Sok-phah (速拍) input mode, D11 passive/focused candidate window, OOV
// Shift+Enter decode, and the on-screen mini keyboard hint panel.

import { expect, test } from "@playwright/test";

import {
  candidates,
  expectText,
  inputMode,
  open,
  panel,
  preedit,
} from "./helpers.mjs";

/** @typedef {import("@playwright/test").Page} Page */

/** @param {Page} page */
const sokphahToggle = (page) =>
  page.getByRole("checkbox", { name: "Sok-phah", exact: true });
/** @param {Page} page */
const sokphahPanel = (page) => page.locator("#sokphah-keyboard");
/** @param {Page} page */
const sokphahSetting = (page) =>
  page.getByRole("checkbox", { name: "Show Sok-phah Mini Keyboard" });
/**
 * @param {Page} page
 * @param {string} key
 */
const sokphahCap = (page, key) =>
  page.locator(`#sokphah-keyboard button[data-key="${key}"]`);

test("enables sok-phah toggle, commits slot 0 via Enter/Space, and decodes OOV on Shift+Enter", async ({
  page,
}) => {
  const editor = await open(page);
  await sokphahToggle(page).check();
  await expect(sokphahToggle(page)).toBeChecked();
  await editor.focus();

  // `tj5wzn5` = 台 (tâi) + 灣 (uân) (primary diphthong+coda); digits type tones in passive mode.
  await editor.pressSequentially("tj5wzn5");
  await expect(preedit(page)).toHaveText("tj5wzn5|");
  await expect(panel(page)).toBeVisible();
  await expect(candidates(page).first()).toContainText("台灣");
  await expect(candidates(page).first().locator(".index")).toHaveText("");
  await expect(candidates(page).nth(1).locator(".index")).toHaveText(";");

  await editor.press("Enter");
  await expectText(editor, "台灣");

  // Dual-accepted medial+packed alias `tj5wud5` also commits 台灣 via Space.
  await editor.pressSequentially("tj5wud5");
  await expect(candidates(page).first()).toContainText("台灣");
  await editor.press("Space");
  await expectText(editor, "台灣台灣");

  // OOV syllable: Shift+Enter decodes phonotactically (TL default).
  await editor.pressSequentially("fik5");
  await expect(preedit(page)).toHaveText("fik5|");
  await editor.press("Shift+Enter");
  await expectText(editor, "台灣台灣phîk");
});

test("POJ input script keeps sok-phah active for POJ output, and TPS masks it", async ({
  page,
}) => {
  const editor = await open(page, {
    settings: { sokphahEnabled: true, sokphahKeyboardShown: true },
  });
  await expect(sokphahPanel(page)).toBeVisible();

  await inputMode(page).selectOption("poj");
  await expect(sokphahToggle(page)).toBeChecked();
  await expect(sokphahToggle(page)).toBeEnabled();
  await editor.focus();
  await editor.pressSequentially("fik5");
  await editor.press("Shift+Enter");
  await expectText(editor, "phêk");

  // Pure POJ via Output Script = Romanization.
  await page.locator('select[name="isTranslateSwapped"]').selectOption("false");
  await editor.focus();
  await editor.pressSequentially("tj5wud5");
  await expect(panel(page)).toBeVisible();
  await editor.press("Enter");
  await expectText(editor, "phêktâi-oân");

  // TPS disables Sok-phah and hides its mini keyboard, then restoring returns both.
  await inputMode(page).selectOption("tps");
  await expect(sokphahToggle(page)).toBeDisabled();
  await expect(sokphahPanel(page)).toBeHidden();
  await inputMode(page).selectOption("poj");
  await expect(sokphahToggle(page)).toBeEnabled();
  await expect(sokphahToggle(page)).toBeChecked();
  await expect(sokphahPanel(page)).toBeVisible();
});

test("D11 passive/focused candidate cycle: ArrowDown focuses, digit picks, Escape unfocuses then cancels", async ({
  page,
}) => {
  const editor = await open(page, { settings: { sokphahEnabled: true } });
  await editor.pressSequentially("tj5");
  await expect(panel(page)).toBeVisible();
  await expect(candidates(page).first().locator(".index")).toHaveText("");

  // ArrowDown focuses and shows 1..9 slot labels.
  await editor.press("ArrowDown");
  await expect(candidates(page).first().locator(".index")).toHaveText("1");

  // First Escape returns to passive typing without discarding preedit.
  await editor.press("Escape");
  await expect(candidates(page).first().locator(".index")).toHaveText("");
  await expect(preedit(page)).toHaveText("tj5|");

  // Focus again and pick slot 1 with digit `1`.
  await editor.press("Tab");
  await expect(candidates(page).first().locator(".index")).toHaveText("1");
  const firstHanji =
    (await candidates(page).first().locator(".text").textContent()) ?? "";
  await editor.press("1");
  await expectText(editor, firstHanji);

  // Focus then double Escape cancels the composition.
  await editor.pressSequentially("tj5");
  await expect(candidates(page).nth(0).locator(".index")).toHaveText("");
  await expect(candidates(page).nth(1).locator(".index")).toHaveText(";");
  await expect(candidates(page).nth(2).locator(".index")).toHaveText("'");
  await expect(candidates(page).nth(3).locator(".index")).toHaveText("/");
  await expect(candidates(page).nth(4).locator(".index")).toHaveText("");
  await editor.press("ArrowDown");
  await expect(candidates(page).first().locator(".index")).toHaveText("1");
  await editor.press("Escape");
  await expect(preedit(page)).toHaveText("tj5|");
  await editor.press("Escape");
  await expect(panel(page)).toBeHidden();
  await expect(preedit(page)).toBeHidden();

  // Passive `;` commits the 2nd candidate, `'` the 3rd, `/` the 4th; idle `;` inserts `；` and idle `'` inserts `、`.
  await editor.pressSequentially("tj5");
  await expect(candidates(page).nth(1).locator(".index")).toHaveText(";");
  const secondHanji =
    (await candidates(page).nth(1).locator(".text").textContent()) ?? "";
  await editor.press(";");
  await expectText(editor, `${firstHanji}${secondHanji}`);

  await editor.pressSequentially("tj5");
  await expect(candidates(page).nth(2).locator(".index")).toHaveText("'");
  const thirdHanji =
    (await candidates(page).nth(2).locator(".text").textContent()) ?? "";
  await editor.press("'");
  await expectText(editor, `${firstHanji}${secondHanji}${thirdHanji}`);

  await editor.pressSequentially("tj5");
  await expect(candidates(page).nth(3).locator(".index")).toHaveText("/");
  const fourthHanji =
    (await candidates(page).nth(3).locator(".text").textContent()) ?? "";
  await editor.press("/");
  await expectText(
    editor,
    `${firstHanji}${secondHanji}${thirdHanji}${fourthHanji}`,
  );

  await editor.press(";");
  await expectText(
    editor,
    `${firstHanji}${secondHanji}${thirdHanji}${fourthHanji}；`,
  );

  await editor.press("'");
  await expectText(
    editor,
    `${firstHanji}${secondHanji}${thirdHanji}${fourthHanji}；、`,
  );

  // Packed `-n`/`-ng` closed finals: `ls5` -> `人`, `kc2` -> `講`.
  await editor.pressSequentially("ls5");
  await expect(
    candidates(page).filter({ hasText: "人" }).first(),
  ).toBeVisible();
  await editor.press("Escape");
  await editor.pressSequentially("kc2");
  await expect(
    candidates(page).filter({ hasText: "講" }).first(),
  ).toBeVisible();
  await editor.press("Escape");
});

test("toggles the sok-phah mini keyboard and clicks caps without losing editor focus", async ({
  page,
}) => {
  await open(page, { settings: { sokphahEnabled: true } });
  await expect(sokphahPanel(page)).toBeHidden();
  await sokphahSetting(page).check();
  await expect(sokphahPanel(page)).toBeVisible();
  await expect(sokphahCap(page, "c")).toContainText("ts");
  await expect(sokphahCap(page, "c")).toContainText("-ong");
  await expect(sokphahCap(page, "d")).toContainText("-an");
  await expect(sokphahCap(page, "p")).toContainText("-in");
  await expect(sokphahCap(page, "w")).toContainText("∅");
  await expect(sokphahCap(page, "w")).toContainText("oo");
  await expect(sokphahCap(page, "v")).toContainText("ng");
  await expect(sokphahCap(page, "v")).toContainText("io");
  await expect(sokphahCap(page, "x")).toContainText("tsh");
  await expect(sokphahCap(page, "x")).toContainText("-ng");
  await expect(sokphahPanel(page)).toContainText("∅ng=wx");
  await expect(sokphahPanel(page)).toContainText("d=-an");
  await expect(sokphahPanel(page)).toContainText("ioo=iw");

  await sokphahCap(page, "t").click();
  await sokphahCap(page, "j").click();
  await sokphahCap(page, "5").click();
  await sokphahCap(page, "w").click();
  await expect(preedit(page)).toHaveText("tj5w|");
  await expect(
    page.evaluate(() => document.activeElement?.closest("#sokphah-keyboard")),
  ).resolves.toBeNull();
});

test("renders CSS-gap virtual syllable boundaries in sok-phah preedit without committing spaces", async ({
  page,
}) => {
  const editor = await open(page, { settings: { sokphahEnabled: true } });
  const gaps = preedit(page).locator(".preedit-gap");

  await editor.pressSequentially("tj5wzn5");
  await expect(preedit(page)).toHaveText("tj5wzn5|");
  await expect(gaps).toHaveCount(1);
  const gapBox = await gaps.first().boundingBox();
  expect(gapBox?.width ?? 0).toBeGreaterThan(0);

  await editor.pressSequentially("gi2");
  await expect(preedit(page)).toHaveText("tj5wzn5gi2|");
  await expect(gaps).toHaveCount(2);

  // Backspace back across syllable boundaries.
  for (let i = 0; i < 6; i++) {
    await editor.press("Backspace");
  }
  await expect(preedit(page)).toHaveText("tj5w|");
  await expect(gaps).toHaveCount(1);
  await editor.press("Backspace");
  await expect(preedit(page)).toHaveText("tj5|");
  await expect(gaps).toHaveCount(0);

  // Explicit hyphen suppresses virtual boundary.
  await editor.press("Escape");
  await editor.pressSequentially("tj5-wzn5");
  await expect(preedit(page)).toHaveText("tj5-wzn5|");
  await expect(gaps).toHaveCount(0);

  // Caret movement preserves virtual boundaries and keeps textContent exact.
  await editor.press("Escape");
  await editor.pressSequentially("tj5wzn5");
  await expect(gaps).toHaveCount(1);
  const caretLeft =
    process.platform === "darwin" ? "Alt+ArrowLeft" : "Control+ArrowLeft";
  for (let i = 0; i < 4; i++) {
    await editor.press(caretLeft);
  }
  await expect(preedit(page)).toHaveText("tj5|wzn5");
  await expect(gaps).toHaveCount(1);

  // Committing writes no virtual spaces.
  await editor.press("Enter");
  await expectText(editor, "台灣");
});
