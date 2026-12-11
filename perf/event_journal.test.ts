import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2267 EventJournal: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2267" } });
  await measure(app, "2267 EventJournal mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2267 EVENTJOURNAL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
