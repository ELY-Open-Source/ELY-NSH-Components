import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1125 IntegrationsGallery: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1125" } });
  await measure(app, "1125 IntegrationsGallery mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1125 INTEGRATIONSGALLERY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
