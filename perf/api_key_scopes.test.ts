import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2631 ApiKeyScopes: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2631" } });
  await measure(app, "2631 ApiKeyScopes mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2631 APIKEYSCOPES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
