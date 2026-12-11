import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2583 FileIngestQueue: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2583" } });
  await measure(app, "2583 FileIngestQueue mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2583 FILEINGESTQUEUE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
