import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1840 PhotoJournal: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1840" } });
  await measure(app, "1840 PhotoJournal mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1840 PHOTOJOURNAL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
