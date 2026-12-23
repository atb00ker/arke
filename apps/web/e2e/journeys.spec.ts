import { readFile } from "node:fs/promises";
import { expect, type Locator, type Page, test } from "@playwright/test";

const TEXT = "Meet me at noon 🗝\n  Bring the spare key.";
const PASSWORD = "ocean-lamp-seven-gravel-tulip";

async function download(page: Page, button: Locator) {
  const [file] = await Promise.all([page.waitForEvent("download"), button.click()]);
  return { name: file.suggestedFilename(), buffer: await readFile(await file.path()) };
}

function asUpload({ name, buffer }: { name: string; buffer: Buffer }) {
  return { name, buffer, mimeType: "application/octet-stream" };
}

async function openKeys(page: Page) {
  await page.getByRole("button", { name: "More" }).click();
  await page.getByRole("button", { name: "Keys" }).click();
  return page.getByRole("dialog", { name: "Settings" });
}

/** Makes a key in Settings, and gives the secret file and the public part. */
async function makeKey(page: Page, kind: "Key File" | "Signing Key", name: string) {
  const settings = await openKeys(page);
  await settings.getByRole("button", { name: `Make A ${kind}` }).click();
  await settings.getByLabel("Name").fill(name);
  await settings.getByLabel("Password", { exact: true }).fill(PASSWORD);
  await settings.getByRole("button", { name: `Make A ${kind}` }).click();
  const secret = await download(page, settings.getByRole("button", { name: `Save ${kind}` }));
  await settings.getByRole("button", { name: "Done" }).click();
  await settings.getByRole("button", { name: "Share" }).click();
  const digits = await settings.getByTestId("digits").innerText();
  const shared = await download(page, settings.getByRole("button", { name: "Save As File" }));
  await settings.getByRole("button", { name: "Close Settings" }).click();
  return { secret, shared, digits };
}

async function addKey(page: Page, name: string, key: { name: string; buffer: Buffer }) {
  const settings = await openKeys(page);
  await settings.getByRole("button", { name: "Add Someone's Key" }).click();
  await settings.getByLabel("Who Is It From").fill(name);
  await settings.getByLabel("Open A File").setInputFiles(asUpload(key));
  const digits = await settings.getByTestId("digits").innerText();
  await settings.getByRole("button", { name: "Add, Compare Later" }).click();
  await settings.getByRole("button", { name: "Close Settings" }).click();
  return digits;
}

test("locks a text with a password from Arke, and unlocks it", async ({ page }) => {
  await page.goto("/");
  await page.getByLabel("Your Text").fill(TEXT);
  await page.getByRole("button", { name: "Make One For Me" }).click();
  await expect(page.getByText("Strong", { exact: true })).toBeVisible();
  const password = await page.getByLabel("Password", { exact: true }).inputValue();
  expect(password.split("-")).toHaveLength(7);
  await page.getByRole("button", { name: "Lock Text" }).click();
  const locked = await page.getByRole("status").locator("pre").innerText();
  expect(locked).not.toContain("noon");

  await page.getByRole("link", { name: "Unlock" }).click();
  await page.getByLabel("Locked Text").fill(`Hi Sam,\n\n${locked}\n\nSee you!`);
  await page.getByLabel("Password", { exact: true }).fill("wrong");
  await page.getByRole("button", { name: "Unlock Text" }).click();
  await expect(page.getByRole("alert")).toContainText("That Password Did Not Unlock It");

  await page.getByLabel("Password", { exact: true }).fill(password);
  await expect(page.getByRole("alert")).toBeHidden();
  await page.getByRole("button", { name: "Unlock Text" }).click();
  await expect(page.getByRole("status").locator("pre")).toHaveText(TEXT, {
    useInnerText: true,
  });

  await page.getByRole("link", { name: "Lock", exact: true }).click();
  await expect(page.getByLabel("Your Text")).toHaveValue(TEXT);
});

test("refuses a password that is easy to guess", async ({ page }) => {
  await page.goto("/");
  await page.getByLabel("Your Text").fill(TEXT);
  await page.getByLabel("Password", { exact: true }).fill("password1");
  await expect(page.getByText("Too Easy To Guess")).toBeVisible();
  await page.getByRole("button", { name: "Lock Text" }).click();
  await expect(page.getByRole("alert")).toContainText("too easy to guess");
});

test("says what is wrong with a text before a password is asked for", async ({ page }) => {
  await page.goto("/unlock/text");
  await page.getByLabel("Locked Text").fill("hello");
  await expect(page.getByRole("alert")).toContainText("This is not protected content");
  await page.getByLabel("Password", { exact: true }).fill(PASSWORD);
  await expect(page.getByRole("button", { name: "Unlock Text" })).toBeDisabled();
});

test("locks a file for a person who opens it with their key file", async ({ browser }) => {
  const content = Buffer.from(Array.from({ length: 100_000 }, (_, position) => position % 251));
  const sam = await (await browser.newContext()).newPage();
  await sam.goto("/");
  const key = await makeKey(sam, "Key File", "Sam's Laptop");
  expect(key.secret.name).toBe("Sam-s-Laptop.key");

  const meera = await (await browser.newContext()).newPage();
  await meera.goto("/lock/file");
  expect(await addKey(meera, "Sam", key.shared)).toBe(key.digits);
  await meera
    .getByLabel("File To Lock")
    .setInputFiles(asUpload({ name: "photo.jpg", buffer: content }));
  await meera.getByLabel("A Key File").check();
  await meera.getByLabel(/^Sam/).check();
  await meera.getByRole("button", { name: "Lock File" }).click();
  const locked = await download(meera, meera.getByRole("button", { name: "Save File" }));
  expect(locked.name).toBe("photo.jpg.age");

  await sam.goto("/unlock/file");
  await sam.getByLabel("File To Unlock").setInputFiles(asUpload(locked));
  await sam.getByLabel("Choose Key File").setInputFiles(asUpload(key.secret));
  await sam.getByLabel("Password Of The File").fill(PASSWORD);
  await sam.getByRole("button", { name: "Unlock File" }).click();
  const opened = await download(sam, sam.getByRole("button", { name: "Save File" }));
  expect(opened.name).toBe("photo.jpg");
  expect(opened.buffer.equals(content)).toBe(true);

  // The browser must remember the public part only.
  const stored = await sam.evaluate(() => JSON.stringify(localStorage));
  expect(stored).toContain("Sam's Laptop");
  expect(stored).not.toContain(PASSWORD);
  expect(stored).not.toContain("SECRET");
  expect(stored).not.toContain("BEGIN");
});

test("signs a text, and finds a change", async ({ page }) => {
  await page.goto("/sign/text");
  const key = await makeKey(page, "Signing Key", "Meera");
  await page.getByLabel("Text To Sign").fill(TEXT);
  await page.getByLabel("Choose Key File").setInputFiles(asUpload(key.secret));
  await page.getByLabel("Password Of The File").fill(PASSWORD);
  await page.getByLabel("Note").fill("For Sam");
  await page.getByRole("button", { name: "Sign Text" }).click();
  const signature = await page.getByRole("status").locator("pre").innerText();

  await page.getByRole("link", { name: "Check" }).click();
  await page.getByLabel("Text To Check").fill(TEXT);
  await page.getByLabel("Signature", { exact: true }).fill(signature);
  await page.getByRole("button", { name: "Check Signature" }).click();
  await expect(page.getByRole("status")).toContainText("Signature Is Good");
  await expect(page.getByRole("status")).toContainText("For Sam");

  await page.getByLabel("Text To Check").fill(TEXT.replace("noon", "one"));
  await expect(page.getByRole("status")).toBeHidden();
  await page.getByRole("button", { name: "Check Signature" }).click();
  await expect(page.getByRole("alert")).toContainText("Signature Is Not Good");
});

test("asks to confirm the key of another person once", async ({ browser }) => {
  const signer = await (await browser.newContext()).newPage();
  await signer.goto("/");
  const key = await makeKey(signer, "Signing Key", "Kiran");

  const page = await (await browser.newContext()).newPage();
  await page.goto("/check/file");
  await addKey(page, "Kiran Rao", key.shared);
  await expect(page.getByText("Is The Key Really From Kiran Rao?")).toBeVisible();
  expect(await page.getByTestId("digits").innerText()).toBe(key.digits);
  await page.getByRole("button", { name: "They Match" }).click();
  await expect(page.getByText("Is The Key Really From Kiran Rao?")).toBeHidden();
  await page.reload();
  await expect(page.getByLabel("Who Should Have Signed It?")).toBeVisible();
  await expect(page.getByText("Is The Key Really From Kiran Rao?")).toBeHidden();
});

test("works without a connection once it is open, and never calls anyone", async ({
  page,
  context,
}) => {
  const outside: string[] = [];
  page.on("request", (request) => {
    if (!request.url().startsWith("http://127.0.0.1:4173/")) outside.push(request.url());
    if (request.method() !== "GET") outside.push(`${request.method()} ${request.url()}`);
  });
  const problems: string[] = [];
  page.on("console", (message) => {
    if (message.type() === "error") problems.push(message.text());
  });

  await page.goto("/", { waitUntil: "networkidle" });
  await context.setOffline(true);
  await page.getByLabel("Your Text").fill(TEXT);
  await page.getByLabel("Password", { exact: true }).fill(PASSWORD);
  await expect(page.getByText("Strong", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Lock Text" }).click();
  await expect(page.getByText("Locked, Ready To Share")).toBeVisible();

  expect(outside).toEqual([]);
  expect(problems).toEqual([]);
});

test("fits a phone", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 740 });
  for (const address of ["/", "/lock/file", "/unlock/text", "/sign/file", "/check/text", "/help"]) {
    await page.goto(address);
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth
    );
    expect(overflow, address).toBe(0);
  }
});
