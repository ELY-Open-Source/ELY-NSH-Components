import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1271 ExtensionCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1271" } });
  await measure(app, "1271 ExtensionCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1271 EXTENSIONCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
