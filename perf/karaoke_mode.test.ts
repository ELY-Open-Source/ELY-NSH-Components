import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1664 KaraokeMode: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1664" } });
  await measure(app, "1664 KaraokeMode mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1664 KARAOKEMODE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
