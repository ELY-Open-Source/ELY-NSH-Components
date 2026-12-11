import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1519 SprinklerControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1519" } });
  await measure(app, "1519 SprinklerControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1519 SPRINKLERCONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
