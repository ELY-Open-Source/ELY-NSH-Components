import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2446 LandUseLayer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2446" } });
  await measure(app, "2446 LandUseLayer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2446 LANDUSELAYER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
