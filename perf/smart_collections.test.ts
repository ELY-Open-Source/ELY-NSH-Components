import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1432 SmartCollections: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1432" } });
  await measure(app, "1432 SmartCollections mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1432 SMARTCOLLECTIONS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
