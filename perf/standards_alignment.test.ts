import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1001 StandardsAlignment: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1001" } });
  await measure(app, "1001 StandardsAlignment mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1001 STANDARDSALIGNMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
