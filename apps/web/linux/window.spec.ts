import { mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { answerDialog, open, startDriver } from "@linux/window";
import { expect, test } from "@playwright/test";

const PASSWORD = "ocean-lamp-seven-gravel-tulip";

test("locks a whole folder, unlocks it and signs the locked file", async () => {
  const testInfo = test.info();
  const work = testInfo.outputPath("work");
  const trip = join(work, "Trip Photos");
  mkdirSync(join(trip, "Day 1"), { recursive: true });
  writeFileSync(join(trip, "Day 1", "beach.jpg"), Buffer.alloc(3_000_000, 7));
  writeFileSync(join(trip, "plan.txt"), "Meet at noon");
  const places = testInfo.outputPath("elsewhere");
  mkdirSync(places);

  const stopDriver = await startDriver();
  const app = await open();
  try {
    await app.press("Files And Folders");
    await app.press("Choose Folder");
    answerDialog("Choose A Folder", trip);
    await app.see("2 files, 3.0 MB");
    await app.fill("Password", PASSWORD);
    await app.press("Lock Folder");
    await app.see("Trip Photos.age");
    await app.see(/Saved in .*work/);
    await app.shot("lock-folder");

    await app.press("Unlock");
    await app.press("Choose File");
    answerDialog("Choose A File", join(work, "Trip Photos.age"));
    await app.see("Locked With A Password");
    await app.fill("Password", "wrong");
    await app.press("Unlock File");
    await app.see("That Password Did Not Unlock It");
    await app.fill("Password", PASSWORD);
    // The original is still there, so the copy gets another name.
    await app.press("Unlock File");
    await app.see("Trip Photos (2)");
    await app.shot("unlock-folder");
    await app.press("Unlock Into Another Folder");
    answerDialog("Choose Where To Save", places);
    await app.see(/elsewhere/);
    await app.press("Unlock File");
    await app.see(/Saved in .*elsewhere/);
    for (const copy of [join(work, "Trip Photos (2)"), join(places, "Trip Photos")]) {
      expect(readFileSync(join(copy, "plan.txt"), "utf8")).toBe("Meet at noon");
      expect(statSync(join(copy, "Day 1", "beach.jpg")).size).toBe(3_000_000);
    }
    expect(readdirSync(work).sort()).toEqual(["Trip Photos", "Trip Photos (2)", "Trip Photos.age"]);

    // A signing key is saved in a folder, read back, and signs the file.
    await app.press("Signature");
    await app.press("File");
    await app.press("Make A Signing Key");
    await app.fill("Name", "Meera");
    await app.fill("Password", PASSWORD);
    await app.press("Make A Signing Key");
    await app.press("Save Signing Key");
    answerDialog("Choose Where To Save", places);
    await app.see("Saved as Meera.sign");
    expect(statSync(join(places, "Meera.sign")).mode & 0o777).toBe(0o600);
    await app.press("Done");
    await app.press("Close Settings");
    await app.press("Choose File");
    answerDialog("Choose A File", join(work, "Trip Photos.age"));
    await app.see("Save The Signature In");
    await app.attach("Choose Key File", join(places, "Meera.sign"));
    await app.fill("Password Of The File", PASSWORD);
    await app.press("Sign File");
    await app.see(/Trip Photos.age.minisig\s+Saved in .*work/);
    await app.shot("sign-file");

    await app.press("Check");
    await app.press("Choose File");
    answerDialog("Choose A File", join(work, "Trip Photos.age"));
    await app.attach("Open A File", join(work, "Trip Photos.age.minisig"));
    await app.press("Check Signature");
    await app.see("Signature Is Good");
  } finally {
    await app.close();
    stopDriver();
  }
});
