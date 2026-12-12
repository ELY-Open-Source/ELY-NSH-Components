import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1289 GroupTrack: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1289" } });
  await measure(app, "1289 GroupTrack theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
