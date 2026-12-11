import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1595 BlueprintImport: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1595" } });
  await measure(app, "1595 BlueprintImport mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1595 BLUEPRINTIMPORT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
