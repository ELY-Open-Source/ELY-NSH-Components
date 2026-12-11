import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0436 ResearchNoteCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0436" } });
  await measure(app, "0436 ResearchNoteCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0436 RESEARCHNOTECARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
