import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1321 DrumKitPads: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1321" } });
  await measure(app, "1321 DrumKitPads mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1321 DRUMKITPADS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
