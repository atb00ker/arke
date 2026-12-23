import { allowFolder, back, install, open, shell, shot, tap } from "@android/phone";
import { expect, type Page, test } from "@playwright/test";

const PASSWORD = "ocean-lamp-seven-gravel-tulip";
const DOCUMENTS = "/sdcard/Documents";
const read = (path: string) => shell(`cat '${DOCUMENTS}/${path}'`);
const names = () => shell("ls", "-A", DOCUMENTS).split("\n").filter(Boolean).sort();

const start = (page: Page, name: string) => page.getByRole("link", { name }).click();
const press = (page: Page, name: string) => page.getByRole("button", { name, exact: true }).click();

test("locks a folder of the phone and unlocks it", async () => {
  shell(`rm -rf ${DOCUMENTS}/*; mkdir -p '${DOCUMENTS}/Trip/Day 1'`);
  shell(`echo -n 'Meet at noon' > '${DOCUMENTS}/Trip/plan.txt'`);
  shell(`head -c 3000000 /dev/urandom > '${DOCUMENTS}/Trip/Day 1/beach.jpg'`);
  const photo = shell(`sha256sum < '${DOCUMENTS}/Trip/Day 1/beach.jpg'`);

  const uninstall = install();
  try {
    const app = await open();
    await expect(app.getByText("Everything Stays On This Phone")).toBeVisible();
    shot("home");

    // A text, with the library in the page.
    await start(app, "Lock Text");
    await app.getByLabel("Your Text").fill("Bring the spare key");
    await app.getByLabel("Password", { exact: true }).fill(PASSWORD);
    await press(app, "Lock Text");
    await expect(app.getByText("Locked, Ready To Share")).toBeVisible();
    shot("lock-text");
    back();
    await expect(app.getByText("Everything Stays On This Phone")).toBeVisible();

    await start(app, "Lock Files");
    await press(app, "Choose Folder");
    await tap(/text="documents"/i);
    await tap(/text="Trip"/);
    await allowFolder();
    await expect(app.getByText("2 files, 3.0 MB")).toBeVisible();
    await expect(app.getByRole("button", { name: "Lock Folder" })).toBeDisabled();
    await press(app, "Save The Locked File In A Folder");
    shot("picker");
    // The picker opens inside of the folder from before.
    await tap(/text="documents"/i);
    await allowFolder();
    await app.getByLabel("Password", { exact: true }).fill(PASSWORD);
    shot("lock-folder");
    await press(app, "Lock Folder");
    await expect(app.getByText("Saved in Documents")).toBeVisible();
    shot("locked-folder");
    expect(names()).toEqual(["Trip", "Trip.age"]);
    back();

    await start(app, "Unlock Files");
    await press(app, "Choose File");
    await tap(/text="Trip.age"/);
    await expect(app.getByText("A Password")).toBeVisible();
    await app.getByLabel("Password", { exact: true }).fill("wrong");
    await press(app, "Unlock File");
    await expect(app.getByRole("alert")).toContainText("That Password Did Not Unlock It");
    expect(names()).toEqual(["Trip", "Trip.age"]);
    await app.getByLabel("Password", { exact: true }).fill(PASSWORD);
    await press(app, "Unlock File");
    await expect(app.getByText("Saved in Documents")).toBeVisible();
    shot("unlocked-folder");
    // The original is still there, so Android gave the copy a number.
    expect(names()).toEqual(["Trip", "Trip (1)", "Trip.age"]);
    expect(read("Trip (1)/plan.txt")).toBe("Meet at noon");
    expect(shell(`sha256sum < '${DOCUMENTS}/Trip (1)/Day 1/beach.jpg'`)).toBe(photo);
  } catch (reason) {
    shot("failure");
    throw reason;
  } finally {
    uninstall();
  }
});
