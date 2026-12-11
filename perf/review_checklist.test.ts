import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1169 ReviewChecklist: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1169" } });
  await measure(app, "1169 ReviewChecklist mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1169 REVIEWCHECKLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
