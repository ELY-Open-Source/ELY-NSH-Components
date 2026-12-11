import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2204 AssetRegistry: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2204" } });
  await measure(app, "2204 AssetRegistry mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2204 ASSETREGISTRY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
