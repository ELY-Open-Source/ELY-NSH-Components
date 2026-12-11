import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2218 AssetHierarchy: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2218" } });
  await measure(app, "2218 AssetHierarchy mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2218 ASSETHIERARCHY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
