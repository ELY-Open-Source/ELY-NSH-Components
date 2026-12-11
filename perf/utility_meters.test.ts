import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2286 UtilityMeters: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2286" } });
  await measure(app, "2286 UtilityMeters mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2286 UTILITYMETERS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
