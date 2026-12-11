import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2093 SaveSlots: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2093" } });
  await measure(app, "2093 SaveSlots mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2093 SAVESLOTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
